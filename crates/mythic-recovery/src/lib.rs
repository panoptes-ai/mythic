// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

//! Blocking, single-owner restart protocol for one authenticated launch.
//! Only a fresh [Recorder] can advance the operation. [recover] inspects
//! independent evidence without replay or repair. See README for host custody.
mod journal;
mod publication;

use std::{
    fmt,
    fs::File,
    num::{NonZeroU32, NonZeroU64},
};

use mythic_audit::{
    AuditError, Checkpoint, Entry, History, Id, Integrity, Reference, Verification,
};
use mythic_workspace::{Commit, Inputs, Job, Receipt};
use serde::{Deserialize, Serialize};

use journal::Journal;
pub use publication::{Integration, Publication, Revision, Revisions, Target};

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Io(std::io::ErrorKind),
    Audit(AuditError),
    Busy,
    Unsafe,
    Changed,
    Corrupt,
    Limit,
    Invalid,
    Stale,
    Denied,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "recovery {self:?}")
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.kind())
    }
}
impl From<AuditError> for Error {
    fn from(error: AuditError) -> Self {
        Self::Audit(error)
    }
}
type Result<T> = std::result::Result<T, Error>;

/// Pinned, distinct private directories. Protect the holder independently
/// against writes, deletion and rollback. Never derive these from a checkout.
#[derive(Clone, Copy)]
pub struct Stores<'a> {
    pub records: &'a File,
    pub holder: &'a File,
    pub audit: &'a File,
}

/// Assigned by the authenticated host before dispatch. Never reuse an ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Launch {
    pub job: Job,
    pub id: Id,
}

#[derive(Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct Binding {
    task: Id,
    actor: Id,
    intent: Reference,
    contract: Reference,
    operation: Reference,
    launch: Id,
}

impl From<Launch> for Binding {
    fn from(launch: Launch) -> Self {
        let b = launch.job.binding;
        Self {
            task: b.task.0,
            actor: b.actor,
            intent: b.intent,
            contract: b.contract,
            operation: launch.job.operation,
            launch: launch.id,
        }
    }
}

/// Host attestations. The birth identifier must distinguish incarnations
/// across PID reuse and reboot. Neither identifier is a bearer credential.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Process {
    pub launch: Id,
    pub pid: NonZeroU32,
    pub birth: Id,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Session {
    pub launch: Id,
    pub provider: Id,
    pub session: Id,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    Succeeded,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    None,
    Pending(Id),
    Confirmed(Id, Outcome),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum End {
    Finished,
    Interrupted,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Event {
    StartV1 {
        binding: Binding,
        base: Revision,
        genesis: Checkpoint,
    },
    Bound(Process, Session),
    Pending(Id),
    Confirmed(Id, Outcome),
    Retained(Revisions),
    Publishing(Revision),
    Published(Revision),
    End(End),
    Anchor(Checkpoint),
}

/// Historical facts. A proposed result is retained even when publication
/// cannot be proved. A terminal lifecycle phase does not imply success.
#[derive(Debug)]
pub struct Record {
    pub launch: Launch,
    pub base: Revision,
    pub effect: Effect,
    pub inputs: Option<Revisions>,
    pub result: Option<Revision>,
    pub receipt_retained: bool,
    pub end: Option<End>,
    pub checkpoint: Checkpoint,
    identity: Option<(Process, Session)>,
}

impl Record {
    fn start(launch: Launch, event: &Event) -> Result<Self> {
        let Event::StartV1 {
            binding,
            base,
            genesis,
        } = event
        else {
            return Err(Error::Corrupt);
        };
        if *binding != Binding::from(launch) {
            return Err(Error::Stale);
        }
        if genesis.count() != 0
            || [binding.operation, binding.intent, binding.contract]
                .iter()
                .any(|r| !(1..=i32::MAX as u32).contains(&r.revision))
        {
            return Err(Error::Invalid);
        }
        Ok(Self {
            launch,
            base: *base,
            effect: Effect::None,
            inputs: None,
            result: None,
            receipt_retained: false,
            end: None,
            checkpoint: *genesis,
            identity: None,
        })
    }

    // Replay validates the same transition rules as the recording path.
    fn apply(&mut self, event: &Event) -> Result<()> {
        if self.end.is_some() {
            return Err(Error::Invalid);
        }
        let settled = !matches!(self.effect, Effect::Pending(_));
        match *event {
            Event::Anchor(next) if self.checkpoint.count().checked_add(1) == Some(next.count()) => {
                self.checkpoint = next
            }
            Event::Bound(process, session)
                if self.identity.is_none()
                    && process.launch == self.launch.id
                    && session.launch == self.launch.id =>
            {
                self.identity = Some((process, session))
            }
            Event::Pending(id)
                if self.identity.is_some()
                    && self.effect == Effect::None
                    && self.inputs.is_none() =>
            {
                self.effect = Effect::Pending(id)
            }
            Event::Confirmed(id, outcome) if self.effect == Effect::Pending(id) => {
                self.effect = Effect::Confirmed(id, outcome)
            }
            Event::Retained(inputs)
                if self.identity.is_some()
                    && self.inputs.is_none()
                    && inputs.base == self.base
                    && settled =>
            {
                self.inputs = Some(inputs)
            }
            Event::Publishing(id) if self.inputs.is_some() && self.result.is_none() => {
                self.result = Some(id)
            }
            Event::Published(id) if self.result == Some(id) && !self.receipt_retained => {
                self.receipt_retained = true
            }
            Event::End(end)
                if self.identity.is_some()
                    && settled
                    && (self.result.is_none() || self.receipt_retained) =>
            {
                self.end = Some(end)
            }
            _ => return Err(Error::Invalid),
        }
        Ok(())
    }
}

/// Transitions consume the writer. Stop after any error, even on an
/// uncertain sync. The only way to reopen existing files is read-only.
#[must_use]
pub struct Recorder<'a> {
    journal: Journal<'a>,
    history: History,
    record: Record,
}

impl<'a> Recorder<'a> {
    /// Record the launch intent before starting a process. Supply the
    /// independently obtained genesis of a fresh, closed SEC-03 history.
    pub fn create(
        stores: Stores<'a>,
        launch: Launch,
        base: &Commit,
        genesis: Checkpoint,
    ) -> Result<Self> {
        let event = Event::StartV1 {
            binding: launch.into(),
            base: base.try_into()?,
            genesis,
        };
        let record = Record::start(launch, &event)?;
        let mut history = History::open(stores.audit)?;
        if history.verify(Some(genesis))?.integrity != Integrity::Verified {
            return Err(Error::Stale);
        }
        let mut journal = Journal::lock(stores, true)?;
        journal.append(&event)?;
        Ok(Self {
            journal,
            history,
            record,
        })
    }

    fn advance(mut self, event: Event) -> Result<Self> {
        self.record.apply(&event)?;
        self.journal.append(&event)?;
        Ok(self)
    }

    /// Retain independently authenticated evidence for this launch.
    pub fn bind(self, process: Process, session: Session) -> Result<Self> {
        self.advance(Event::Bound(process, session))
    }

    /// One effect per operation revision. Only dispatch after success and
    /// a fresh host policy and ownership check at the effect boundary.
    pub fn pending(self, command: Id) -> Result<Self> {
        self.advance(Event::Pending(command))
    }

    /// Supply an independently established outcome, never an audit claim.
    pub fn confirm(self, command: Id, outcome: Outcome) -> Result<Self> {
        self.advance(Event::Confirmed(command, outcome))
    }

    /// Record the exact retained candidate and reviewed target.
    pub fn retain(self, inputs: &Inputs) -> Result<Self> {
        self.advance(Event::Retained(inputs.try_into()?))
    }

    /// At the last RUN-02 Publish callback, before permitting the ref update.
    pub fn publishing(self, inputs: &Inputs, result: &Commit) -> Result<Self> {
        if self.record.inputs != Some(inputs.try_into()?) {
            return Err(Error::Stale);
        }
        self.advance(Event::Publishing(result.try_into()?))
    }

    /// Record only a matching receipt actually returned by RUN-02.
    pub fn published(self, receipt: &Receipt) -> Result<Self> {
        if self.record.launch.job != receipt.job
            || self.record.inputs != Some((&receipt.inputs).try_into()?)
        {
            return Err(Error::Stale);
        }
        self.advance(Event::Published((&receipt.result).try_into()?))
    }

    /// Append an already authorized observation. Recheck custody after the
    /// audit sync. Losing it leaves a visible, unacknowledged suffix.
    pub fn observe(mut self, entry: &Entry, still_owned: impl FnOnce() -> bool) -> Result<Self> {
        let job = self.record.launch.job;
        let b = job.binding;
        if entry.actor != b.actor
            || entry.intent != b.intent
            || entry.contract != b.contract
            || entry.operation != job.operation
        {
            return Err(Error::Stale);
        }
        // A full journal cannot retain another checkpoint. Refuse before
        // changing the audit file, rather than creating an avoidable gap.
        self.journal.reserve_frame()?;
        let next = self.history.writer(self.record.checkpoint)?.append(entry)?;
        if !still_owned() {
            return Err(Error::Denied);
        }
        self.advance(Event::Anchor(next))
    }

    /// Supply a confirmed host disposition. Drops both locks after syncing.
    pub fn end(self, end: End) -> Result<()> {
        self.advance(Event::End(end)).map(drop)
    }
}

/// Current authority and ownership, serialized by the host. Advance the
/// epoch for every policy or ownership change, including revoke/regrant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Access {
    pub epoch: NonZeroU64,
    pub resume: Resume,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resume {
    SameSession,
    Unsupported,
    Unknown,
}

/// An independently acquired live channel must pin the observed peer. An
/// exit requires affirmative evidence for this incarnation, not a failed probe.
pub enum Probe<C> {
    Connected(Process, Session, C),
    Exited(Process),
    Unknown,
}

/// Trusted, launch-specific host. Do not use saved values as probe results.
/// No callbacks may start, signal, retry or resume work. See README.
pub trait Host {
    type Channel;

    /// Return None unless the actor can inspect and owns this exact launch.
    /// For SameSession also require current permission to attach.
    fn current(&mut self, launch: Launch) -> Option<Access>;

    /// Acquire a bounded, passive connection to the independently known peer.
    fn probe(&mut self) -> Probe<Self::Channel>;

    /// Final bounded liveness and identity check on the pinned connection.
    fn confirm(&mut self, channel: &Self::Channel) -> Option<(Process, Session)>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gap {
    Audit,
    Launch,
    Effect,
    Publication,
    Negotiation,
    Identity,
    Unavailable,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Status<C> {
    Live(C),
    Finished,
    Interrupted,
    Unsupported,
    Unknown(Gap),
}

/// Locks remain held while inspecting the report or using a live channel.
/// A fresh attempt must reacquire them and all independent evidence.
#[must_use]
pub struct Recovery<'a, C> {
    pub record: Record,
    pub verification: Verification,
    pub publication: Publication,
    status: Status<C>,
    _journal: Journal<'a>,
    _history: History,
}

impl<C> Recovery<'_, C> {
    pub fn status(&self) -> &Status<C> {
        &self.status
    }
}

impl Record {
    fn publication(&self, target: Option<&Target<'_>>) -> Publication {
        match (self.inputs, target) {
            (None, None) => Publication::None,
            (Some(inputs), Some(target)) => {
                target.inspect(self.launch.job, inputs, self.result, self.receipt_retained)
            }
            _ => Publication::Unknown,
        }
    }

    fn reconcile<H: Host>(
        &self,
        host: &mut H,
        access: Access,
        publication: Publication,
        integrity: Integrity,
        journal: &mut Journal<'_>,
        history: &mut History,
    ) -> Result<Status<H::Channel>> {
        let refresh = |host: &mut H| {
            let latest = host.current(self.launch).ok_or(Error::Denied)?;
            if latest.epoch != access.epoch {
                return Err(Error::Stale);
            }
            Ok(latest.resume)
        };
        let resume = refresh(host)?;
        if integrity != Integrity::Verified {
            return Ok(Status::Unknown(Gap::Audit));
        }
        if matches!(publication, Publication::Unknown | Publication::Observed) {
            return Ok(Status::Unknown(Gap::Publication));
        }
        if matches!(self.effect, Effect::Pending(_)) {
            return Ok(Status::Unknown(Gap::Effect));
        }
        if let Some(end) = self.end {
            return Ok(match end {
                End::Finished => Status::Finished,
                End::Interrupted => Status::Interrupted,
            });
        }
        let Some(identity) = self.identity else {
            return Ok(Status::Unknown(Gap::Launch));
        };
        if self.inputs.is_some() {
            // RUN-02 freezes a candidate only after quiescence. Never reconnect
            // to its former writer, even when the ref and receipt are intact.
            return Ok(Status::Interrupted);
        }
        if let Some(status) = unavailable(access.resume).or_else(|| unavailable(resume)) {
            return Ok(status);
        }
        // Both peer calls can wait. Revalidate the complete evidence under
        // the same custody epoch before relying on either response.
        let mut revalidate = |host: &mut H| -> Result<Option<Status<H::Channel>>> {
            if let Some(status) = unavailable(refresh(host)?) {
                return Ok(Some(status));
            }
            journal.recheck()?;
            if history.verify(Some(self.checkpoint))?.integrity != Integrity::Verified {
                return Err(Error::Changed);
            }
            Ok(unavailable(refresh(host)?))
        };
        let probe = host.probe();
        if let Some(status) = revalidate(host)? {
            return Ok(status);
        }
        Ok(match probe {
            Probe::Unknown => Status::Unknown(Gap::Unavailable),
            Probe::Exited(process) if process == identity.0 => Status::Interrupted,
            Probe::Connected(process, session, channel) if (process, session) == identity => {
                let proof = host.confirm(&channel);
                if let Some(status) = revalidate(host)? {
                    return Ok(status);
                }
                if proof == Some(identity) {
                    Status::Live(channel)
                } else {
                    Status::Unknown(Gap::Identity)
                }
            }
            _ => Status::Unknown(Gap::Identity),
        })
    }
}

fn unavailable<C>(resume: Resume) -> Option<Status<C>> {
    match resume {
        Resume::SameSession => None,
        Resume::Unsupported => Some(Status::Unsupported),
        Resume::Unknown => Some(Status::Unknown(Gap::Negotiation)),
    }
}

/// Read-only boot reconciliation. Supply freshly verified managed history
/// under stable custody. Any error means no attachment and unknown outcome.
pub fn recover<'a, H: Host>(
    stores: Stores<'a>,
    launch: Launch,
    target: Option<&Target<'_>>,
    host: &mut H,
) -> Result<Recovery<'a, H::Channel>> {
    let access = host.current(launch).ok_or(Error::Denied)?;
    let mut journal = Journal::lock(stores, false)?;
    let mut history = History::open(stores.audit)?;
    let events = journal.load()?;
    let (first, rest) = events.split_first().ok_or(Error::Corrupt)?;
    let mut record = Record::start(launch, first)?;
    for event in rest {
        record.apply(event).map_err(|_| Error::Corrupt)?;
    }
    let verification = history.verify(Some(record.checkpoint))?;
    journal.check()?;
    let publication = record.publication(target);
    let status = record.reconcile(
        host,
        access,
        publication,
        verification.integrity,
        &mut journal,
        &mut history,
    )?;
    Ok(Recovery {
        record,
        verification,
        publication,
        status,
        _journal: journal,
        _history: history,
    })
}
