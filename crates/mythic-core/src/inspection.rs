// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! An inspection is a historical selection. Only an explicit visit changes it.
//! Keeping the inspected evidence separate from the selected object allows
//! comparing a proposal with evidence that belongs to another revision.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Recorded,
    MissingBaseline,
    Pending,
    Removed,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target<S, E, R> {
    pub selection: S,
    pub evidence: E,
    pub revision: R,
}

/// Exact navigation return point. It intentionally cannot restore the old
/// current revision, support or any authority from the time of departure.
pub struct ReturnPoint<S, E, R, F> {
    target: Target<S, E, R>,
    focus: F,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lookup<S, E, R> {
    target: Target<S, E, R>,
    current: R,
    generation: u64,
}

/// A projection, never a permission to perform an operation.
pub struct Inspection<S, E, R> {
    inspected: Target<S, E, R>,
    current: R,
    support: Support,
    generation: u64,
}

impl<S: Copy + Eq, E: Copy + Eq, R: Copy + Eq> Inspection<S, E, R> {
    pub fn new(target: Target<S, E, R>) -> Self {
        Self {
            inspected: target,
            current: target.revision,
            support: Support::Recorded,
            generation: 0,
        }
    }

    pub fn inspected(&self) -> Target<S, E, R> {
        self.inspected
    }
    pub fn current(&self) -> (R, Support) {
        (self.current, self.support)
    }

    pub fn bookmark<F>(&self, focus: F) -> ReturnPoint<S, E, R, F> {
        ReturnPoint {
            target: self.inspected,
            focus,
        }
    }

    pub fn resume<F>(&self, point: ReturnPoint<S, E, R, F>) -> Option<F> {
        (self.inspected == point.target).then_some(point.focus)
    }

    pub fn visit(&mut self, selection: S, evidence: E) {
        self.inspected.selection = selection;
        self.inspected.evidence = evidence;
        self.invalidate();
    }

    pub fn advance(&mut self, revision: R, support: Support) {
        self.invalidate();
        self.current = revision;
        self.support = support;
    }

    fn invalidate(&mut self) {
        self.generation = self.generation.saturating_add(1);
        if self.support == Support::Pending {
            self.support = Support::Unavailable;
        }
    }

    pub fn begin_lookup(&mut self) -> Option<Lookup<S, E, R>> {
        // Exhaustion must never revive a ticket from a previous visit.
        self.generation = self.generation.checked_add(1)?;
        self.support = Support::Pending;
        Some(Lookup {
            target: self.inspected,
            current: self.current,
            generation: self.generation,
        })
    }

    pub fn finish_lookup(&mut self, lookup: Lookup<S, E, R>, result: Support) -> bool {
        if self.support != Support::Pending
            || result == Support::Pending
            || self.generation != lookup.generation
            || lookup.target != self.inspected
            || self.current != lookup.current
        {
            return false;
        }
        self.support = result;
        true
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scenario {
    #[default]
    Acknowledgment,
    Disconnect,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Moment {
    Request,
    #[default]
    Revoked,
    Verified,
}

impl Moment {
    pub const ALL: [Self; 3] = [Self::Request, Self::Revoked, Self::Verified];

    pub fn step(self, forward: bool) -> Self {
        match (self, forward) {
            (Self::Request, true) | (Self::Verified, false) => Self::Revoked,
            (Self::Revoked, true) => Self::Verified,
            (Self::Revoked, false) => Self::Request,
            _ => self,
        }
    }

    pub fn line(self, file: File) -> usize {
        match (self, file) {
            (Self::Request, File::Test) => 441,
            (Self::Revoked, File::Test) => 455,
            (Self::Verified, File::Test) => 464,
            (Self::Request, File::Gate) => 275,
            (Self::Revoked, File::Gate) => 379,
            (Self::Verified, File::Gate) => 377,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    Test,
    Gate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision {
    Tested,
    Simulated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub file: File,
    pub line: usize,
}

pub type ReviewReturn<F> = ReturnPoint<Scenario, Moment, Revision, F>;

pub struct Review {
    pub run: Inspection<Scenario, Moment, Revision>,
    pub source: Source,
    pub pinned: bool,
    pub output: bool,
}

impl Default for Review {
    fn default() -> Self {
        Self {
            run: Inspection::new(Target {
                selection: Scenario::default(),
                evidence: Moment::default(),
                revision: Revision::Tested,
            }),
            source: Source {
                file: File::Test,
                line: Moment::default().line(File::Test),
            },
            pinned: false,
            output: false,
        }
    }
}

impl Review {
    pub fn select(&mut self, scenario: Scenario, moment: Moment) {
        self.run.visit(scenario, moment);
        if !self.pinned && !self.output {
            self.follow(self.source.file);
        }
    }

    pub fn follow(&mut self, file: File) {
        self.jump(Source {
            file,
            line: self.run.inspected().evidence.line(file),
        });
    }

    pub fn jump(&mut self, source: Source) {
        self.source = source;
        self.output = false;
    }

    pub fn toggle_pin(&mut self) {
        self.pinned = !self.pinned;
        if !self.pinned {
            self.follow(self.source.file);
        }
    }
}

/// Navigation stores only locations in the immutable recording. The active
/// revision, lookup generation, preview rule and private text never travel back.
struct Location<V> {
    target: Target<Scenario, Moment, Revision>,
    source: Source,
    pinned: bool,
    output: bool,
    viewport: V,
}

impl<V> Location<V> {
    fn capture(review: &Review, viewport: V) -> Self {
        Self {
            target: review.run.inspected(),
            source: review.source,
            pinned: review.pinned,
            output: review.output,
            viewport,
        }
    }
}

pub struct History<V> {
    back: std::collections::VecDeque<Location<V>>,
    forward: Vec<Location<V>>,
}

impl<V> Default for History<V> {
    fn default() -> Self {
        Self {
            back: Default::default(),
            forward: Vec::new(),
        }
    }
}

impl<V> History<V> {
    pub fn record(&mut self, review: &Review, viewport: V) {
        self.forward.clear();
        if self.back.len() == 70 {
            self.back.pop_front();
        }
        self.back.push_back(Location::capture(review, viewport));
    }

    pub fn can_go(&self, forward: bool) -> bool {
        if forward {
            !self.forward.is_empty()
        } else {
            !self.back.is_empty()
        }
    }

    pub fn travel(&mut self, forward: bool, review: &mut Review, viewport: V) -> Option<V> {
        let location = if forward {
            let next = self.forward.pop()?;
            self.back.push_back(Location::capture(review, viewport));
            next
        } else {
            let previous = self.back.pop_back()?;
            self.forward.push(Location::capture(review, viewport));
            previous
        };
        review
            .run
            .visit(location.target.selection, location.target.evidence);
        review.source = location.source;
        review.pinned = location.pinned;
        review.output = location.output;
        Some(location.viewport)
    }
}
