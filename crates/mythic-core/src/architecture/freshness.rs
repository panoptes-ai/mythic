// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Window-local Dispatch comparison. Only the host can associate a source edit
//! with a verified history point. A lifecycle transition is never a source fact.
use super::links::{Decision, ProductChange, Record, Sample};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Retry,
    KeepTime,
}

impl Branch {
    pub fn other(self) -> Self {
        match self {
            Self::Retry => Self::KeepTime,
            Self::KeepTime => Self::Retry,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Retry => "retry",
            Self::KeepTime => "keep-time",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub branch: Branch,
    pub revision: u8,
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} r{}", self.branch.name(), self.revision)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Saved,
    FromNow,
    FromRetry,
}

impl Rule {
    pub fn expression(self) -> &'static str {
        match self {
            Self::Saved => "job.deadline",
            Self::FromNow => "now + limit",
            Self::FromRetry => "retry_at + limit",
        }
    }

    /// One-hour example with a 09:45 retry. A prediction, never an observation.
    pub fn prediction(self) -> &'static str {
        match self {
            Self::Saved => "10:00",
            Self::FromNow | Self::FromRetry => "10:45",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edit {
    pub source: Source,
    pub rule: Rule,
}

pub const FIRST_EDIT: Edit = Edit {
    source: Source {
        branch: Branch::Retry,
        revision: 4,
    },
    rule: Rule::FromNow,
};
pub const SECOND_EDIT: Edit = Edit {
    source: Source {
        branch: Branch::Retry,
        revision: 5,
    },
    rule: Rule::FromRetry,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    Missing,
    Conflict,
    Capacity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    Current,
    Pending,
    Stale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Claim {
    Deadline,
    Check,
    Decision,
    Transfer,
    Proposal,
}

pub const CLAIMS: [Claim; 5] = [
    Claim::Deadline,
    Claim::Check,
    Claim::Decision,
    Claim::Transfer,
    Claim::Proposal,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Working(Source),
    Tested(Source),
    Adopted(Record),
    Observed(Record),
    Proposed(Record),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub target: Target,
    pub freshness: Freshness,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub latest: Edit,
    pub tested: Source,
    pub analyzed: Source,
}

impl Snapshot {
    pub fn evidence(self, claim: Claim) -> Evidence {
        use Freshness::*;
        let source = self.latest.source;
        let (target, freshness) = match claim {
            Claim::Deadline => (
                Target::Working(source),
                if self.analyzed == source {
                    Current
                } else {
                    Pending
                },
            ),
            Claim::Check => (
                Target::Tested(self.tested),
                if self.tested == source {
                    Current
                } else {
                    Stale
                },
            ),
            Claim::Decision => (Target::Adopted(Decision::First.statement().record), Current),
            Claim::Transfer => (Target::Observed(Record(28, 1)), Current),
            Claim::Proposal => (Target::Proposed(Decision::Week.statement().record), Current),
        };
        Evidence { target, freshness }
    }
}

/// The link interpretation can change independently of the decision or code.
pub fn retry_link(sample: &Sample) -> Option<(Record, super::links::Relation)> {
    let link = Decision::First
        .links()
        .find(|l| l.change() == ProductChange::Retry)?;
    Some((
        sample
            .current(link)
            .map_or_else(|| link.original(), |c| c.record),
        sample.relation(link),
    ))
}

// Keep all admitted source facts for exact retry detection. Only the newest
// derived deadline analysis per branch needs work. No unbounded event queue.
pub const MAX_EDITS: usize = 64;
struct Track {
    edits: Vec<Edit>,
    snapshot: Snapshot,
    gap: Option<Gap>,
    pending: Option<Analysis>,
}

/// Single-use work identity. Equality of revision numbers alone cannot
/// authenticate a response after re-entry, replay or window replacement.
#[derive(Clone)]
pub struct Analysis(Arc<Edit>);

impl Analysis {
    pub fn input(&self) -> Edit {
        *self.0
    }
}

impl Track {
    fn new(branch: Branch) -> Self {
        let source = Source {
            branch,
            revision: 3,
        };
        let latest = Edit {
            source,
            rule: Rule::Saved,
        };
        Self {
            edits: vec![latest],
            snapshot: Snapshot {
                latest,
                tested: source,
                analyzed: source,
            },
            gap: None,
            pending: None,
        }
    }

    fn stop(&mut self, gap: Gap) -> Gap {
        self.pending = None;
        *self.gap.get_or_insert(gap)
    }

    fn append(&mut self, edit: Edit) -> Result<bool, Gap> {
        if let Some(gap) = self.gap {
            return Err(gap);
        }
        let offset = usize::from(edit.source.revision).checked_sub(3);
        if let Some(old) = offset.and_then(|i| self.edits.get(i)) {
            return if old == &edit {
                Ok(false)
            } else {
                Err(self.stop(Gap::Conflict))
            };
        }
        if offset != Some(self.edits.len()) {
            return Err(self.stop(Gap::Missing));
        }
        if self.edits.len() >= MAX_EDITS {
            return Err(self.stop(Gap::Capacity));
        }
        self.edits.push(edit);
        self.snapshot.latest = edit;
        self.pending = None;
        Ok(true)
    }
}

pub struct Comparison {
    retry: Track,
    keep_time: Track,
}

impl Default for Comparison {
    fn default() -> Self {
        Self {
            retry: Track::new(Branch::Retry),
            keep_time: Track::new(Branch::KeepTime),
        }
    }
}

impl Comparison {
    pub const HELD: Record = Record(40, 2);

    fn track_mut(&mut self, branch: Branch) -> &mut Track {
        match branch {
            Branch::Retry => &mut self.retry,
            Branch::KeepTime => &mut self.keep_time,
        }
    }

    pub fn snapshot(&self, branch: Branch) -> Result<Snapshot, Gap> {
        let track = match branch {
            Branch::Retry => &self.retry,
            Branch::KeepTime => &self.keep_time,
        };
        match track.gap {
            Some(gap) => Err(gap),
            None => Ok(track.snapshot),
        }
    }

    /// Returns false for an exact replay. A gap fences this branch until a
    /// fresh comparison is built from a verified prefix.
    pub fn append(&mut self, edit: Edit) -> Result<bool, Gap> {
        self.track_mut(edit.source.branch).append(edit)
    }

    pub fn missing_suffix(&mut self, branch: Branch) {
        self.track_mut(branch).stop(Gap::Missing);
    }

    pub fn cancel(&mut self, branch: Branch) {
        self.track_mut(branch).pending = None;
    }

    pub fn begin(&mut self, branch: Branch) -> Option<Analysis> {
        let track = self.track_mut(branch);
        let snapshot = track.snapshot;
        if track.gap.is_some()
            || snapshot.latest.source == snapshot.analyzed
            || track.pending.is_some()
        {
            return None;
        }
        let work = Analysis(Arc::new(snapshot.latest));
        track.pending = Some(work.clone());
        Some(work)
    }

    /// Acknowledges the sample analysis only. Test evidence remains at the
    /// exact source that was exercised, even when the expression is unchanged.
    pub fn finish(&mut self, work: Analysis) -> bool {
        let track = self.track_mut(work.input().source.branch);
        if !track
            .pending
            .as_ref()
            .is_some_and(|ticket| Arc::ptr_eq(&ticket.0, &work.0))
        {
            return false;
        }
        track.pending = None;
        track.snapshot.analyzed = work.input().source;
        true
    }
}
