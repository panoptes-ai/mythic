// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Per-job revocation for the trusted fixture host. Use one serialized owner
//! on a blocking worker. See README for the independent retention contract.

mod marker;

use mythic_audit::{self as audit, Checkpoint, Id, Reference};
use mythic_cancellation::{self as stop, Action, Escalation, Launch, Reply, Request, Tree};
use mythic_workspace::{self as workspace, Effect, Inputs, Job, Project, Receipt};

/// Identity from an authenticated host review. Never deserialize a grant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub job: Job,
    pub authority: Reference,
    pub revision: u64,
}

/// Effective host ceilings for the fixed fixtures. Each action also needs
/// current custody and an independent review of the exact target.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Access {
    pub work: bool,
    pub integrate: bool,
    pub request: bool,
    pub escalate: bool,
    pub remove: bool,
}

/// Trusted host response for the reviewed ticket at a publication barrier.
/// A policy change invalidates that review even if permissions expand.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Review {
    Approve,
    Deny,
    Replace(Access),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    Launch,
    MarkerLaunch,
    MarkerCommit,
    Request,
    Escalate,
    Remove,
    Integrate,
    Inspect,
    Reconcile,
    Stage,
    Publish,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Denial {
    Stale,
    Withdrawn,
    Unreviewed,
    Unverified,
    WrongLaunch,
    LostCustody,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Containment {
    NoLaunch,
    Starting,
    Unconfirmed,
    LostCustody,
    Verified,
}

/// A historical snapshot. Available actions still need a fresh check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Status {
    pub containment: Containment,
    pub request: Request,
    pub reply: Reply,
    pub escalation: Escalation,
    pub parent_exited: bool,
    pub reaped: Option<std::process::ExitStatus>,
    pub can_request: bool,
    pub can_escalate: bool,
    pub evidence_gap: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Fact {
    Adopted(Access),
    RejectedChange,
    Checked(Step, Result<(), Denial>),
    Observed(Status, stop::Removal),
    Marker(Step, mythic_enforcement::Outcome),
    Integrated { receipt: Receipt, replay: bool },
    IntegrationFailed { uncertain: bool },
}

/// Retain this event independently, including the whole SEC-03 checkpoint.
/// Only marker observations have a corresponding v0 record.
#[derive(Debug)]
pub struct Event {
    pub sequence: u32,
    pub current: Ticket,
    pub attempted: Ticket,
    /// The attempted launch on process checks, otherwise the bound launch.
    pub launch: Option<Launch>,
    pub fact: Fact,
    pub checkpoint: Checkpoint,
    pub record: Option<Reference>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Invalid,
    Denied(Denial),
    Audit(audit::AuditError),
    Retention,
    Fenced,
    Control(stop::Error),
    Integration(workspace::Error),
    Marker(mythic_enforcement::Outcome),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "revocation {self:?}")
    }
}

impl std::error::Error for Error {}

#[derive(Debug)]
pub struct RetentionError;

/// One fresh history, one operation, at most one process tree. Never reuse
/// the owner or its record series across jobs, restarts or custody changes.
pub struct Gate<'a, R> {
    ticket: Ticket,
    access: Access,
    series: Id,
    writer: audit::Writer<'a>,
    checkpoint: Checkpoint,
    sequence: u32,
    retain: R,
    fenced: bool,
    launch: Option<Launch>,
    containment: Containment,
    request: Request,
    reply: Reply,
    escalation: Escalation,
    parent_exited: bool,
    reaped: Option<std::process::ExitStatus>,
    marker: Option<marker::Marker<'a>>,
}

impl<'a, R: FnMut(Event) -> Result<(), RetentionError>> Gate<'a, R> {
    /// The host authenticates the initial snapshot and owns the private
    /// history, genesis checkpoint and fresh evidence series.
    pub fn new(
        ticket: Ticket,
        access: Access,
        series: Id,
        history: &'a mut audit::History,
        genesis: Checkpoint,
        retain: R,
    ) -> Result<Self, Error> {
        let binding = ticket.job.binding;
        if genesis.count() != 0
            || ticket.revision == 0
            || [
                binding.intent,
                binding.contract,
                ticket.job.operation,
                ticket.authority,
            ]
            .iter()
            .any(|r| r.id == series || !(1..=i32::MAX as u32).contains(&r.revision))
        {
            return Err(Error::Invalid);
        }
        let mut gate = Self {
            ticket,
            access,
            series,
            writer: history.writer(genesis).map_err(Error::Audit)?,
            checkpoint: genesis,
            sequence: 0,
            retain,
            fenced: false,
            launch: None,
            containment: Containment::NoLaunch,
            request: Request::Pending,
            reply: Reply::Pending,
            escalation: Escalation::None,
            parent_exited: false,
            reaped: None,
            marker: None,
        };
        gate.record(ticket, Fact::Adopted(access))?;
        Ok(gate)
    }

    fn record(&mut self, attempted: Ticket, fact: Fact) -> Result<(), Error> {
        self.append(attempted, self.launch, fact, None)
    }

    fn append(
        &mut self,
        attempted: Ticket,
        launch: Option<Launch>,
        fact: Fact,
        entry: Option<audit::Entry>,
    ) -> Result<(), Error> {
        if self.fenced {
            return Err(Error::Fenced);
        }
        // A failed sink can leave a synced frame without a trusted anchor.
        // Reopen admission only after the entire event was retained.
        self.fenced = true;
        if self.sequence >= audit::MAX_ENTRIES {
            return Err(Error::Audit(audit::AuditError::Limit));
        }
        self.sequence += 1;
        if let Some(entry) = &entry {
            self.checkpoint = self.writer.append(entry).map_err(Error::Audit)?;
        }
        (self.retain)(Event {
            sequence: self.sequence,
            current: self.ticket,
            attempted,
            launch,
            fact,
            checkpoint: self.checkpoint,
            record: entry.map(|e| e.record),
        })
        .map_err(|_| Error::Retention)?;
        self.fenced = false;
        Ok(())
    }

    /// Only the trusted policy owner may submit an explicitly adopted change.
    /// Compare the entire old ticket, including owner and operation revision.
    pub fn replace(&mut self, expected: Ticket, access: Access) -> Result<Ticket, Error> {
        if self.fenced {
            return Err(Error::Fenced);
        }
        if expected != self.ticket {
            self.record(expected, Fact::RejectedChange)?;
            return Err(Error::Denied(Denial::Stale));
        }
        let Some(revision) = expected.revision.checked_add(1) else {
            self.fenced = true;
            return Err(Error::Fenced);
        };
        self.ticket.revision = revision;
        self.access = access;
        self.record(expected, Fact::Adopted(access))?;
        Ok(self.ticket)
    }

    fn check(
        &mut self,
        ticket: Ticket,
        step: Step,
        launch: Option<Launch>,
        reviewed: bool,
        extra: Result<(), Denial>,
    ) -> Result<(), Error> {
        let allowed = match step {
            Step::Launch | Step::MarkerLaunch | Step::MarkerCommit => self.access.work,
            Step::Request => self.access.request,
            Step::Escalate => self.access.escalate,
            Step::Remove => self.access.remove,
            Step::Integrate | Step::Inspect | Step::Reconcile | Step::Stage | Step::Publish => {
                self.access.integrate
            }
        };
        let decision = if ticket != self.ticket {
            Err(Denial::Stale)
        } else if !allowed {
            Err(Denial::Withdrawn)
        } else if !reviewed {
            Err(Denial::Unreviewed)
        } else {
            extra
        };
        // Leave room for the outcome before admitting another effect.
        if !self.fenced && decision.is_ok() && self.sequence >= audit::MAX_ENTRIES - 1 {
            self.fenced = true;
            return Err(Error::Audit(audit::AuditError::Limit));
        }
        self.append(ticket, launch, Fact::Checked(step, decision), None)?;
        decision.map_err(Error::Denied)
    }

    /// Use inside every Tree::launch admission, including each busy retry.
    /// Uncertain startup consumes the launch identity.
    pub fn admit(&mut self, ticket: Ticket, launch: Launch, reviewed: bool) -> Result<(), Error> {
        let valid = launch.job == self.ticket.job
            && self.marker.is_none()
            && (self.launch.is_none()
                || (self.launch == Some(launch) && self.containment == Containment::Starting));
        let identity = valid.then_some(()).ok_or(Denial::WrongLaunch);
        self.check(ticket, Step::Launch, Some(launch), reviewed, identity)?;
        self.launch = Some(launch);
        self.containment = Containment::Starting;
        Ok(())
    }

    /// The returned identity is for this RUN-03 callback only. Keep the
    /// serialized owner through the effect. Deny the callback on any error.
    pub fn control(
        &mut self,
        ticket: Ticket,
        launch: Launch,
        action: Action<'_>,
        reviewed: bool,
    ) -> Result<Launch, Error> {
        let step = match action {
            Action::Request => Step::Request,
            Action::Escalate => Step::Escalate,
            Action::Remove { .. } => Step::Remove,
        };
        let custody = if self.launch != Some(launch) {
            Err(Denial::WrongLaunch)
        } else if self.containment == Containment::LostCustody {
            Err(Denial::LostCustody)
        } else if self.containment == Containment::Starting
            || (step == Step::Remove) != (self.containment == Containment::Verified)
        {
            Err(Denial::Unverified)
        } else {
            Ok(())
        };
        self.check(ticket, step, Some(launch), reviewed, custody)?;
        Ok(launch)
    }

    pub fn status(&self) -> Status {
        let live = self.containment == Containment::Unconfirmed && !self.fenced;
        Status {
            containment: self.containment,
            request: self.request,
            reply: self.reply,
            escalation: self.escalation,
            parent_exited: self.parent_exited,
            reaped: self.reaped,
            evidence_gap: self.fenced,
            can_request: live && self.access.request && self.request == Request::Pending,
            can_escalate: live
                && self.access.escalate
                && self.request != Request::Pending
                && self.reaped.is_none()
                && self.escalation == Escalation::None,
        }
    }

    /// Read the actual owned tree, never a caller-constructed Evidence value.
    pub fn observe(&mut self, tree: &mut Tree) -> Result<Status, Error> {
        if self.launch != Some(tree.evidence().launch) {
            return Err(Error::Denied(Denial::WrongLaunch));
        }
        let result = tree.observe().map(|_| ());
        let evidence = tree.evidence();
        self.request = evidence.request;
        self.reply = evidence.reply;
        self.escalation = evidence.escalation;
        self.parent_exited = evidence.parent_exited;
        self.reaped = evidence.reaped;
        if result == Err(stop::Error::LostCustody) {
            self.containment = Containment::LostCustody;
        } else if result.is_ok() && evidence.verified {
            self.containment = Containment::Verified;
        } else if result.is_ok() {
            self.containment = Containment::Unconfirmed;
        }
        let status = self.status();
        self.record(
            self.ticket,
            Fact::Observed(status, evidence.removal.clone()),
        )?;
        result.map_err(Error::Control)?;
        Ok(status)
    }

    /// The host reviews the exact files, inputs and final commit. Apply
    /// Report pending policy changes through Review::Replace.
    pub fn integrate(
        &mut self,
        project: &mut Project,
        ticket: Ticket,
        inputs: &Inputs,
        mut review: impl FnMut(&Effect<'_>) -> Review,
    ) -> Result<Receipt, Error> {
        let quiescent = matches!(
            self.containment,
            Containment::NoLaunch | Containment::Verified
        )
        .then_some(())
        .ok_or(Denial::Unverified);
        self.check(ticket, Step::Integrate, self.launch, true, quiescent)?;
        let mut check = Ok(());
        let mut replay = true;
        let result = project.integrate(ticket.job, inputs, |effect| {
            let step = match effect {
                Effect::Inspect { .. } => Step::Inspect,
                Effect::Reconcile { .. } => Step::Reconcile,
                Effect::Publish { result: None, .. } => Step::Stage,
                Effect::Publish {
                    result: Some(_), ..
                } => Step::Publish,
                _ => return false,
            };
            replay = false;
            let reviewed = match review(&effect) {
                Review::Approve => true,
                Review::Deny => false,
                Review::Replace(access) => {
                    if let Err(error) = self.replace(ticket, access) {
                        check = Err(error);
                        return false;
                    }
                    false
                }
            };
            check = self.check(ticket, step, self.launch, reviewed, Ok(()));
            check.is_ok()
        });
        check?;
        match result {
            Ok(receipt) => {
                self.record(
                    ticket,
                    Fact::Integrated {
                        receipt: receipt.clone(),
                        replay,
                    },
                )?;
                Ok(receipt)
            }
            Err(error) => {
                self.record(
                    ticket,
                    Fact::IntegrationFailed {
                        uncertain: error == workspace::Error::Uncertain,
                    },
                )?;
                Err(Error::Integration(error))
            }
        }
    }
}
