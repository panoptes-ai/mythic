// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! The only v0 native operation here is the fixed offline SEC-02 marker.

use super::{Denial, Error, Fact, Gate, RetentionError, Step, Ticket};
use mythic_audit::{self as audit, Id, ObservedAt, Reference};
use mythic_enforcement::{self as sec, Denial as Reason, MarkerTest, Outcome};
use uuid::Uuid;

pub(super) struct Marker<'a> {
    test: MarkerTest<'a>,
    policy: sec::Policy,
    evidence: Reference,
}

fn matches_reference(reference: Reference, supplied: sec::Reference) -> bool {
    let mut buffer = Uuid::encode_buffer();
    let name = Uuid::from_u128(supplied.id).urn().encode_lower(&mut buffer);
    reference.revision == supplied.revision && Id::try_from(&*name) == Ok(reference.id)
}

impl<'a, R: FnMut(super::Event) -> Result<(), RetentionError>> Gate<'a, R> {
    /// Bind the host's validated FMT-02 exchange and approved SEC-02 profile
    /// once. The helper stays private. The returned path is for test probes.
    pub fn queue_marker(
        &mut self,
        exchange: sec::Exchange<'a>,
        policy: sec::Policy,
        evidence: Reference,
        helper: &'a sec::VerifiedHelper,
    ) -> Result<std::path::PathBuf, Error> {
        if self.fenced
            || self.launch.is_some()
            || self.marker.is_some()
            || !self.access.work
            || self.ticket.revision != policy.revision
            || !matches_reference(self.ticket.job.operation, exchange.operation)
            || !matches_reference(self.ticket.authority, exchange.authority)
            || evidence.id == self.series
            || !(1..=i32::MAX as u32).contains(&evidence.revision)
        {
            return Err(Error::Invalid);
        }
        let test = MarkerTest::queue(exchange, policy, Some(helper)).map_err(Error::Marker)?;
        let target = test.target();
        self.marker = Some(Marker {
            test,
            policy,
            evidence,
        });
        Ok(target)
    }

    pub fn launch_marker(&mut self, ticket: Ticket, at: ObservedAt) -> Result<(), Error> {
        self.marker_step(ticket, Step::MarkerLaunch, at)
    }

    pub fn commit_marker(&mut self, ticket: Ticket, at: ObservedAt) -> Result<(), Error> {
        self.marker_step(ticket, Step::MarkerCommit, at)
    }

    fn marker_step(&mut self, ticket: Ticket, step: Step, at: ObservedAt) -> Result<(), Error> {
        let marker = self.marker.as_ref().ok_or(Error::Invalid)?;
        let evidence = marker.evidence;
        let fresh = (self.ticket.revision == marker.policy.revision)
            .then_some(())
            .ok_or(Denial::Stale);
        let check = self.check(ticket, step, None, true, fresh);
        let (outcome, class) = match check {
            Ok(()) => {
                let marker = self.marker.as_mut().ok_or(Error::Invalid)?;
                let result = if step == Step::MarkerLaunch {
                    marker.test.launch(&marker.policy)
                } else {
                    marker.test.commit(&marker.policy)
                };
                (result.outcome, result.class())
            }
            Err(Error::Denied(_))
                if !self.access.work
                    && ticket.job == self.ticket.job
                    && ticket.authority == self.ticket.authority =>
            {
                (Outcome::Denied(Reason::Revoked), sec::Class::Enforced)
            }
            Err(error) => return Err(error),
        };
        let fact = Fact::Marker(step, outcome);
        let Some(decision) = project(outcome, class, self.ticket.authority.revision) else {
            // Neither stale host checks nor unknown writes are v0 policy reasons.
            self.record(ticket, fact)?;
            return Err(Error::Marker(outcome));
        };
        let job = self.ticket.job;
        let entry = audit::Entry {
            record: Reference {
                id: self.series,
                revision: self.sequence + 1,
            },
            observed_at: at,
            actor: job.binding.actor,
            intent: job.binding.intent,
            contract: job.binding.contract,
            execution_version: 0,
            policy_version: sec::Decision::POLICY_VERSION,
            operation: job.operation,
            requested_authority: self.ticket.authority,
            required_evidence: evidence,
            decision,
            observation: match (outcome, step) {
                (Outcome::Allowed, Step::MarkerLaunch) => {
                    audit::Observation::LocalProcess(audit::Outcome::Success)
                }
                _ => audit::Observation::DecisionOnly,
            },
        };
        self.append(ticket, None, fact, Some(entry))?;
        check?;
        if outcome != Outcome::Allowed {
            return Err(Error::Marker(outcome));
        }
        Ok(())
    }
}

fn project(outcome: Outcome, class: sec::Class, revision: u32) -> Option<audit::Decision> {
    use audit::Reason as Row;
    let reason = match outcome {
        Outcome::Allowed => Row::Satisfied,
        Outcome::Denied(Reason::Revoked) => Row::Revoked,
        Outcome::Denied(Reason::InvalidInput) => Row::InvalidInput,
        Outcome::Denied(Reason::UnresolvedAuthority) => Row::UnresolvedAuthority,
        Outcome::Denied(Reason::UnsafeTarget) => Row::UnsafeTarget,
        Outcome::Denied(Reason::OutsideGrant) => Row::OutsideGrant,
        Outcome::Denied(Reason::OutsideUser) => Row::OutsideUser,
        Outcome::Denied(Reason::OutsideProject) => Row::OutsideProject,
        Outcome::Denied(Reason::OutsideTask) => Row::OutsideTask,
        Outcome::Denied(Reason::EffectMismatch) => Row::EffectMismatch,
        Outcome::MissingGuarantee(_) => Row::MissingGuarantee,
        Outcome::InsufficientEnforcement => Row::InsufficientEnforcement,
        Outcome::Denied(Reason::Stale) | Outcome::Unknown => return None,
    };
    let resolved = !matches!(
        reason,
        Row::InvalidInput | Row::Revoked | Row::UnresolvedAuthority
    );
    let mut scope = audit::Scope::new();
    if outcome == Outcome::Allowed {
        scope.push(audit::Permission::RunAnalyzer);
        scope.push(audit::Permission::ReplaceGraph);
    }
    Some(audit::Decision {
        resolved_revision: resolved.then_some(revision),
        scope,
        reason,
        class: match class {
            sec::Class::Enforced => audit::Class::Enforced,
            _ => audit::Class::Unproven,
        },
    })
}
