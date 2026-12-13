// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Bounded, in-memory decision history for one authenticated user.
//! Only the host can submit selections and authorize transitions. Source text,
//! audit observations and portable claims are never interpreted as actions.

mod portable;

pub use mythic_audit::{Id, ObservedAt, Reference};
use std::{fmt, sync::Arc};

// A revision needs at most three records in the standalone inspector.
const MAX_REVISIONS: usize = 64;

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    InvalidInput,
    Limit,
    Conflict,
    Stale,
    InvalidTransition,
    Denied,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "decision {self:?}")
    }
}

impl std::error::Error for Error {}

fn validate(reference: Reference) -> Result<(), Error> {
    if !(1..=i32::MAX as u32).contains(&reference.revision) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

/// Host setting for this selection. Declining has no effect on other work.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Capture {
    Decline,
    HumanOnly,
    IncludeSuggestions,
}

/// Who initiated capture, independent of the attributed author and later adopter.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Origin {
    Human,
    Suggestion { agent: Id, ambiguous: bool },
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Event {
    Message,
    DirectAction,
    Execution,
}

/// The exact selected bytes are local. Never pass a private excerpt.
#[derive(Eq, PartialEq)]
pub enum Content {
    Excerpt(String),
    Redacted,
    Unavailable,
}

/// A selection has its own evidence identity. An optional SEC-03 observation
/// refers to Entry::record in a covered audit page, never to the operation.
#[derive(Eq, PartialEq)]
pub struct Source {
    pub evidence: Reference,
    pub observed_at: ObservedAt,
    pub event: Event,
    pub content: Content,
    pub audit: Option<Reference>,
}

impl Source {
    fn conflicts_with(&self, other: &Self) -> bool {
        self.evidence == other.evidence && self != other
    }

    fn validate(&self) -> Result<(), Error> {
        validate(self.evidence)?;
        if let Some(audit) = self.audit {
            validate(audit)?;
            if audit.id == self.evidence.id {
                return Err(Error::InvalidInput);
            }
        }
        if let Content::Excerpt(text) = &self.content
            && (text.is_empty() || text.len() > 16_384)
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
}

/// Missing rationale remains unknown. Alternatives are never chosen implicitly.
#[derive(Eq, PartialEq)]
pub struct Intent {
    pub statement: String,
    pub rationale: Option<String>,
    pub alternatives: Vec<String>,
}

impl Intent {
    fn validate(&self) -> Result<(), Error> {
        if self.alternatives.len() > 16 {
            return Err(Error::Limit);
        }
        let mut budget = 4096_usize;
        for text in std::iter::once(&self.statement)
            .chain(&self.rationale)
            .chain(&self.alternatives)
        {
            budget = budget.checked_sub(text.len()).ok_or(Error::Limit)?;
            if text.trim().is_empty()
                || text
                    .chars()
                    .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
            {
                return Err(Error::InvalidInput);
            }
        }
        Ok(())
    }
}

/// Host-assigned identifiers must be stable across retries. The link identifies
/// the relationship between the selected evidence and this decision.
pub struct Selection {
    pub decision: Id,
    pub link: Id,
    pub scope: Reference,
    pub origin: Origin,
    pub attributed_to: Id,
    pub source: Source,
    pub intent: Intent,
}

/// A fresh host resolution, never decoded from portable data. Return no
/// authorization for revoked, expired, unverified or out-of-scope grants.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Delegation {
    pub reference: Reference,
    pub agent: Id,
    pub responsible_user: Id,
    pub scope: Reference,
    pub contract: Reference,
}

/// Authenticated action on one exact revision. Provenance identifies this
/// action independently of the captured source and any delegation.
#[derive(Eq, PartialEq)]
pub struct Authorization {
    pub target: Reference,
    pub scope: Reference,
    pub source: Reference,
    pub actor: Id,
    pub provenance: Reference,
    pub observed_at: ObservedAt,
    pub delegation: Option<Delegation>,
}

/// Only adoption may be delegated. A correction cannot edit the intent.
pub enum Action {
    Adopt,
    Reject,
    CorrectAttribution(Id),
    Amend { intent: Intent, source: Source },
    Supersede(Reference),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    Captured,
    Adopted,
    Rejected,
    AttributionCorrected,
    Amended,
    Superseded(Reference),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lifecycle {
    Proposed,
    Accepted,
    Rejected,
    Superseded,
}

/// Read-only snapshot. Unchanged selections and intent are shared across history.
#[derive(Eq, PartialEq)]
pub struct Revision {
    pub reference: Reference,
    pub link: Id,
    pub scope: Reference,
    pub origin: Origin,
    pub attributed_to: Id,
    pub source: Arc<Source>,
    pub intent: Arc<Intent>,
    pub change: Change,
    pub authorization: Option<Authorization>,
}

impl Revision {
    pub fn lifecycle(&self) -> Lifecycle {
        match self.change {
            Change::Captured | Change::AttributionCorrected | Change::Amended => {
                Lifecycle::Proposed
            }
            Change::Adopted => Lifecycle::Accepted,
            Change::Rejected => Lifecycle::Rejected,
            Change::Superseded(_) => Lifecycle::Superseded,
        }
    }
}

/// Replays do not append. A conflict keeps both copies but blocks mutation.
/// Distinct candidates remain separately addressable for human review.
#[derive(Debug, Eq, PartialEq)]
#[must_use]
pub enum Outcome {
    Declined,
    Proposed,
    Replay,
    Conflict,
    Ambiguous,
    Duplicate(Reference),
    Competing(Reference),
}

/// An append-only batch. A host must retain the batch when rotating at the limit.
pub struct Decisions {
    user: Id,
    revisions: Vec<Revision>,
}

impl Decisions {
    pub fn new(user: Id) -> Self {
        Self {
            user,
            revisions: Vec::new(),
        }
    }

    pub fn history(&self) -> &[Revision] {
        &self.revisions
    }

    /// Only proposed revisions enter through capture, including direct actions.
    pub fn capture(&mut self, setting: Capture, selection: Selection) -> Result<Outcome, Error> {
        if setting == Capture::Decline
            || (setting == Capture::HumanOnly && selection.origin != Origin::Human)
        {
            return Ok(Outcome::Declined);
        }
        validate(selection.scope)?;
        selection.intent.validate()?;
        self.check_source(&selection.source, selection.decision, selection.link)?;
        if selection.decision == selection.link
            || matches!(selection.origin, Origin::Suggestion { agent, .. } if agent == self.user)
        {
            return Err(Error::InvalidInput);
        }
        let candidate = Revision {
            reference: Reference {
                id: selection.decision,
                revision: 1,
            },
            link: selection.link,
            scope: selection.scope,
            origin: selection.origin,
            attributed_to: selection.attributed_to,
            source: Arc::new(selection.source),
            intent: Arc::new(selection.intent),
            change: Change::Captured,
            authorization: None,
        };
        if self.revisions.contains(&candidate) {
            return Ok(Outcome::Replay);
        }
        self.check_capacity()?;
        let outcome = if self.has_conflict(&candidate) {
            Outcome::Conflict
        } else {
            self.compare(&candidate)
        };
        self.revisions.push(candidate);
        Ok(outcome)
    }

    fn check_capacity(&self) -> Result<(), Error> {
        if self.revisions.len() >= MAX_REVISIONS {
            return Err(Error::Limit);
        }
        Ok(())
    }

    fn check_source(&self, source: &Source, decision: Id, link: Id) -> Result<(), Error> {
        source.validate()?;
        if [decision, link].contains(&source.evidence.id) {
            return Err(Error::InvalidInput);
        }
        for prior in &self.revisions {
            if [prior.reference.id, prior.link].contains(&source.evidence.id)
                || [decision, link].contains(&prior.source.evidence.id)
                || prior.link == decision
                || prior.reference.id == link
                || (prior.link == link && prior.reference.id != decision)
                || prior.authorization.as_ref().is_some_and(|auth| {
                    [decision, link, source.evidence.id].contains(&auth.provenance.id)
                })
            {
                return Err(Error::Conflict);
            }
        }
        Ok(())
    }

    fn has_conflict(&self, candidate: &Revision) -> bool {
        self.revisions.iter().any(|r| {
            (r.reference == candidate.reference && r != candidate)
                || r.source.conflicts_with(&candidate.source)
        })
    }

    fn compare(&self, candidate: &Revision) -> Outcome {
        let mut outcome = Outcome::Proposed;
        for prior in &self.revisions {
            if prior.reference.id == candidate.reference.id {
                continue;
            }
            if prior.scope != candidate.scope {
                continue;
            }
            if prior.intent.statement == candidate.intent.statement {
                outcome = Outcome::Duplicate(prior.reference);
            } else if prior.source.evidence == candidate.source.evidence
                && outcome == Outcome::Proposed
            {
                outcome = Outcome::Competing(prior.reference);
            }
        }
        if outcome == Outcome::Proposed
            && matches!(
                candidate.origin,
                Origin::Suggestion {
                    ambiguous: true,
                    ..
                }
            )
        {
            return Outcome::Ambiguous;
        }
        outcome
    }

    /// A fork of the original capture or its evidence affects the whole history.
    pub fn current(&self, id: Id) -> Result<&Revision, Error> {
        let mut history = self.revisions.iter().filter(|r| r.reference.id == id);
        if history.clone().any(|r| self.has_conflict(r)) {
            return Err(Error::Conflict);
        }
        history.next_back().ok_or(Error::Stale)
    }

    /// Invoke the trusted host synchronously after validation. It must authenticate
    /// this exact action, recheck live authority and provenance, and serialize
    /// revocation with this call. Returning None denies the action.
    pub fn apply(
        &mut self,
        target: Reference,
        action: Action,
        authorize: impl FnOnce(&Revision, &Action) -> Option<Authorization>,
    ) -> Result<Reference, Error> {
        let prior = self.current(target.id)?;
        if prior.reference != target {
            return Err(Error::Stale);
        }
        self.check_capacity()?;
        let change = self.check_action(prior, &action)?;
        let approval = authorize(prior, &action).ok_or(Error::Denied)?;
        self.check_authorization(prior, &action, &approval)?;

        let reference = Reference {
            id: target.id,
            revision: target.revision + 1,
        };
        let attributed_to = match &action {
            Action::CorrectAttribution(actor) => *actor,
            _ => prior.attributed_to,
        };
        let (intent, source) = match action {
            Action::Amend { intent, source } => (Arc::new(intent), Arc::new(source)),
            _ => (Arc::clone(&prior.intent), Arc::clone(&prior.source)),
        };
        self.revisions.push(Revision {
            reference,
            link: prior.link,
            scope: prior.scope,
            origin: prior.origin,
            attributed_to,
            source,
            intent,
            change,
            authorization: Some(approval),
        });
        Ok(reference)
    }

    fn check_action(&self, prior: &Revision, action: &Action) -> Result<Change, Error> {
        use Lifecycle::{Accepted, Proposed};
        match (prior.lifecycle(), action) {
            (Proposed, Action::Adopt) => Ok(Change::Adopted),
            (Proposed, Action::Reject) => Ok(Change::Rejected),
            (Proposed | Accepted, Action::CorrectAttribution(actor))
                if *actor != prior.attributed_to =>
            {
                Ok(Change::AttributionCorrected)
            }
            (Proposed | Accepted, Action::Amend { intent, source }) => {
                intent.validate()?;
                if *intent == *prior.intent {
                    return Err(Error::InvalidTransition);
                }
                self.check_source(source, prior.reference.id, prior.link)?;
                if self
                    .revisions
                    .iter()
                    .any(|r| r.source.conflicts_with(source))
                {
                    return Err(Error::Conflict);
                }
                Ok(Change::Amended)
            }
            (Accepted, Action::Supersede(replacement)) if replacement.id != prior.reference.id => {
                let next = self.current(replacement.id)?;
                if next.reference != *replacement {
                    return Err(Error::Stale);
                }
                if next.lifecycle() != Accepted || next.scope != prior.scope {
                    return Err(Error::InvalidTransition);
                }
                Ok(Change::Superseded(*replacement))
            }
            _ => Err(Error::InvalidTransition),
        }
    }

    fn check_authorization(
        &self,
        prior: &Revision,
        action: &Action,
        auth: &Authorization,
    ) -> Result<(), Error> {
        validate(auth.provenance)?;
        if auth.target != prior.reference
            || auth.source != prior.source.evidence
            || auth.scope != prior.scope
            || auth.provenance == auth.scope
            || matches!(action, Action::Amend { source, .. }
                if source.evidence.id == auth.provenance.id || source.audit == Some(auth.provenance))
            || self.revisions.iter().any(|r| {
                [r.reference.id, r.source.evidence.id, r.link].contains(&auth.provenance.id)
                    || r.source.audit == Some(auth.provenance)
                    || r.authorization
                        .as_ref()
                        .is_some_and(|a| a.provenance == auth.provenance)
            })
        {
            return Err(Error::Denied);
        }
        let Some(grant) = auth.delegation else {
            return (auth.actor == self.user).then_some(()).ok_or(Error::Denied);
        };
        let Origin::Suggestion { agent, .. } = prior.origin else {
            return Err(Error::Denied);
        };
        if !matches!(action, Action::Adopt)
            || prior.change != Change::Captured
            || auth.actor != agent
            || grant.agent != agent
            || grant.responsible_user != self.user
            || grant.scope != prior.scope
            || [grant.reference, grant.contract].contains(&auth.provenance)
            || self.compare(prior) != Outcome::Proposed
        {
            return Err(Error::Denied);
        }
        validate(grant.reference)?;
        validate(grant.contract)
    }
}
