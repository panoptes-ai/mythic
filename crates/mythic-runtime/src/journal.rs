// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! One SEC-03 append per bound command, including rejected transitions.

use crate::{
    Command, Error, Event, MAX_EVENTS, Rejection, RetentionError, Stamp, Status, Task, TaskId,
};
use mythic_audit::{self as audit, Checkpoint, Id, Observation, Outcome, Reason};
use mythic_enforcement::{self as sec, Denial};

pub(crate) struct Journal<'a, R> {
    writer: Option<audit::Writer<'a>>,
    retain: R,
    pub events: Vec<Event>,
}

impl<'a, R: FnMut(Checkpoint) -> Result<(), RetentionError>> Journal<'a, R> {
    pub fn new(
        history: &'a mut audit::History,
        genesis: Checkpoint,
        mut retain: R,
    ) -> Result<Self, Error> {
        if genesis.count() != 0 {
            // A nonempty history requires RUN-05 replay before accepting work.
            return Err(Error::Conflict);
        }
        let writer = history.writer(genesis).map_err(Error::Audit)?;
        retain(genesis).map_err(|_| Error::Retention)?;
        Ok(Self {
            writer: Some(writer),
            retain,
            events: Vec::new(),
        })
    }

    pub fn stopped(&self) -> bool {
        self.writer.is_none()
    }

    pub fn check(&self, task: TaskId, id: Id, command: Command) -> Result<bool, Error> {
        if self.stopped() {
            return Err(Error::Stopped);
        }
        if let Some(prior) = self.events.iter().find(|event| event.entry.record.id == id) {
            if prior.task != task || prior.command != command {
                return Err(Error::Conflict);
            }
            return match prior.rejection {
                Some(reason) => Err(Error::Rejected(reason)),
                None => Ok(true),
            };
        }
        if self.events.len() >= MAX_EVENTS {
            return Err(Error::Capacity);
        }
        Ok(false)
    }

    pub fn append(
        &mut self,
        task: &Task,
        stamp: Stamp,
        command: Command,
        decision: sec::Decision,
        status: Status,
        rejection: Option<Rejection>,
    ) -> Result<(), Error> {
        // Taking the writer fences every subsequent command on any failure,
        // including a synced frame whose new checkpoint could not be retained.
        let mut writer = self.writer.take().ok_or(Error::Stopped)?;
        let missing = match decision.outcome {
            sec::Outcome::MissingGuarantee(index) => Some(
                task.exchange
                    .required
                    .get(index)
                    .ok_or(Error::Audit(audit::AuditError::InvalidEntry))?
                    .clone(),
            ),
            _ => None,
        };
        let entry = audit::Entry {
            record: audit::Reference {
                id: stamp.command_id,
                revision: 1,
            },
            observed_at: stamp.observed_at,
            actor: task.binding.actor,
            intent: task.binding.intent,
            contract: task.binding.contract,
            execution_version: 0,
            policy_version: sec::Decision::POLICY_VERSION,
            operation: task.exchange.operation.audit,
            requested_authority: task.exchange.authority.audit,
            required_evidence: task.exchange.evidence,
            decision: project(decision).map_err(Error::Audit)?,
            observation: match command {
                Command::Evidence(_) => Observation::ProviderClaim(Outcome::Success),
                Command::Fail => Observation::ProviderClaim(Outcome::Failure),
                Command::Disconnect => Observation::ProviderClaim(Outcome::Unknown),
                Command::ConfirmCancellation => Observation::ProviderClaim(Outcome::Cancelled),
                _ => Observation::DecisionOnly,
            },
        };
        let head = writer.append(&entry).map_err(Error::Audit)?;
        (self.retain)(head).map_err(|_| Error::Retention)?;
        self.events.push(Event {
            sequence: head.count(),
            task: task.binding.task,
            command,
            entry,
            policy_revision: decision.policy_revision,
            missing,
            status,
            rejection,
        });
        self.writer = Some(writer);
        Ok(())
    }
}

// SEC-03 v0 has no "stale" row. A host fence is recorded separately
// from the unmodified simulation decision that preceded it.
fn project(decision: sec::Decision) -> Result<audit::Decision, audit::AuditError> {
    use sec::Outcome::*;
    let reason = match decision.outcome {
        Allowed => Reason::Satisfied,
        MissingGuarantee(_) => Reason::MissingGuarantee,
        InsufficientEnforcement => Reason::InsufficientEnforcement,
        Denied(Denial::InvalidInput) => Reason::InvalidInput,
        Denied(Denial::Revoked) => Reason::Revoked,
        Denied(Denial::UnresolvedAuthority) => Reason::UnresolvedAuthority,
        Denied(Denial::UnsafeTarget) => Reason::UnsafeTarget,
        Denied(Denial::OutsideGrant) => Reason::OutsideGrant,
        Denied(Denial::OutsideUser) => Reason::OutsideUser,
        Denied(Denial::OutsideProject) => Reason::OutsideProject,
        Denied(Denial::OutsideTask) => Reason::OutsideTask,
        Denied(Denial::EffectMismatch) => Reason::EffectMismatch,
        Denied(Denial::Stale) | Unknown => return Err(audit::AuditError::InvalidEntry),
    };
    let mut scope = audit::Scope::new();
    if decision.scope == sec::Scope::READ {
        scope.push(audit::Permission::ReadGraph);
    }
    Ok(audit::Decision {
        resolved_revision: decision.resolved.map(|reference| reference.revision),
        scope,
        class: audit::Class::Simulated,
        reason,
    })
}
