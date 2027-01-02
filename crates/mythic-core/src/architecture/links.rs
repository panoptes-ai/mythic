// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Decision links in the single, immutable Dispatch dataset. The typed keys
//! below each denote one exact revision. A different edition needs new keys.
use super::{Error, Inspection, Item, MAX_NOTES, NOTE_LIMIT, valid_text};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record(pub u8, pub u8);

impl std::fmt::Display for Record {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} · r{}", self.0, self.1)
    }
}

/// Claims about earlier decisions. No variant is a grant to act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adoption {
    Explicit,
    Delegated { grant: Record },
    Proposed,
    Superseded { by: Decision },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    First,
    Utc,
    Day,
    Week,
    Restart,
}

pub struct Statement {
    pub record: Record,
    pub title: &'static str,
    pub source: Record,
    pub excerpt: &'static str,
    pub adoption: Adoption,
}

impl Decision {
    pub fn statement(self) -> Statement {
        match self {
            Self::First => Statement {
                record: Record(31, 2),
                title: "Keep the first deadline",
                source: Record(51, 1),
                excerpt: "Set the deadline once, when the job enters the queue. A retry must never extend it.",
                adoption: Adoption::Explicit,
            },
            Self::Utc => Statement {
                record: Record(32, 2),
                title: "Store deadlines in UTC",
                source: Record(54, 1),
                excerpt: "Use UTC for the deadline across all workers.",
                adoption: Adoption::Delegated {
                    grant: Record(52, 1),
                },
            },
            Self::Day => Statement {
                record: Record(7, 1),
                title: "Expire undelivered jobs after one day",
                source: Record(7, 1),
                excerpt: "Expire undelivered jobs after one day",
                adoption: Adoption::Proposed,
            },
            Self::Week => Statement {
                record: Record(33, 1),
                title: "Wait seven days before expiry",
                source: Record(55, 1),
                excerpt: "Give disconnected workers seven days to catch up.",
                adoption: Adoption::Proposed,
            },
            Self::Restart => Statement {
                record: Record(34, 3),
                title: "Restart the clock on retry",
                source: Record(53, 1),
                excerpt: "Give every attempt a fresh deadline.",
                adoption: Adoption::Superseded { by: Self::First },
            },
        }
    }

    pub fn conflict(self) -> Option<Self> {
        match self {
            Self::Day => Some(Self::Week),
            Self::Week => Some(Self::Day),
            _ => None,
        }
    }

    pub fn links(self) -> impl Iterator<Item = Link> {
        LINKS.into_iter().filter(move |l| l.decision == self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductChange {
    Retry,
    Display,
    Rename,
}

impl ProductChange {
    pub fn record(self) -> Record {
        match self {
            Self::Retry => Record(40, 2),
            Self::Display => Record(41, 1),
            Self::Rename => Record(42, 1),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Retry => "Keep the deadline on retry",
            Self::Display => "Show the deadline in the queue",
            Self::Rename => "Rename the queue helper",
        }
    }

    pub fn links(self) -> impl Iterator<Item = Link> {
        LINKS.into_iter().filter(move |l| l.change == self)
    }

    pub fn expected(self) -> Option<Behavior> {
        match self {
            Self::Retry => Some(Behavior::KeepDeadline),
            Self::Display => Some(Behavior::CommonCutoff),
            Self::Rename => None,
        }
    }
}

/// Illustrative intent only. No observation in this sample measures expiry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behavior {
    KeepDeadline,
    CommonCutoff,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    Location,
    Flow,
    Responsibility,
    Policy,
}

impl Evidence {
    pub fn item(self) -> Item {
        match self {
            Self::Location => Item::Include,
            Self::Flow => Item::Transfer,
            Self::Responsibility => Item::Review,
            Self::Policy => Item::Expiry,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Supports,
    Related,
    Contradicts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    id: u8,
    decision: Decision,
    change: ProductChange,
}

impl Link {
    const fn new(id: u8, decision: Decision, change: ProductChange) -> Self {
        Self {
            id,
            decision,
            change,
        }
    }

    pub fn original(self) -> Record {
        Record(self.id, 1)
    }

    pub fn decision(self) -> Decision {
        self.decision
    }

    pub fn change(self) -> ProductChange {
        self.change
    }

    pub fn proposal(self) -> Relation {
        match self.decision {
            Decision::First | Decision::Utc => Relation::Supports,
            _ => Relation::Related,
        }
    }

    pub fn evidence(self) -> &'static [Evidence] {
        use Evidence::*;
        match self.change {
            ProductChange::Retry | ProductChange::Display => {
                &[Policy, Responsibility, Flow, Location]
            }
            ProductChange::Rename => &[],
        }
    }
}

pub const WEEK: Link = Link::new(63, Decision::Week, ProductChange::Retry);
pub const DAY: Link = Link::new(62, Decision::Day, ProductChange::Retry);
pub const LINKS: [Link; 7] = [
    Link::new(60, Decision::First, ProductChange::Retry),
    Link::new(61, Decision::Utc, ProductChange::Retry),
    DAY,
    WEEK,
    Link::new(64, Decision::Restart, ProductChange::Retry),
    Link::new(65, Decision::First, ProductChange::Display),
    Link::new(66, Decision::Utc, ProductChange::Display),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Linked(Link),
    Unknown,
}

impl Selection {
    pub fn change(self) -> ProductChange {
        match self {
            Self::Linked(link) => link.change,
            Self::Unknown => ProductChange::Rename,
        }
    }

    pub fn link(self) -> Option<Link> {
        match self {
            Self::Linked(link) => Some(link),
            Self::Unknown => None,
        }
    }

    pub fn follow(self, change: ProductChange) -> Self {
        let current = self.link().map(Link::decision);
        change
            .links()
            .find(|l| Some(l.decision) == current)
            .or_else(|| change.links().next())
            .map_or(Self::Unknown, Self::Linked)
    }
}

#[derive(Debug)]
pub struct Correction {
    pub record: Record,
    pub link: Link,
    pub relation: Relation,
    pub reason: Box<str>,
    pub undone: bool,
}

pub struct Sample {
    selected: Selection,
    edits: Vec<Correction>,
    pins: Vec<Link>,
}

impl Sample {
    pub fn selected(&self) -> Selection {
        self.selected
    }

    pub fn pins(&self) -> &[Link] {
        &self.pins
    }

    pub fn history(&self, link: Link) -> impl DoubleEndedIterator<Item = &Correction> {
        self.edits.iter().filter(move |e| e.link == link)
    }

    pub fn current(&self, link: Link) -> Option<&Correction> {
        self.history(link).rev().find(|e| !e.undone)
    }

    pub fn relation(&self, link: Link) -> Relation {
        self.current(link)
            .map_or_else(|| link.proposal(), |e| e.relation)
    }
}

impl Default for Sample {
    fn default() -> Self {
        Self {
            selected: Selection::Linked(WEEK),
            edits: Vec::new(),
            pins: Vec::new(),
        }
    }
}

/// Generation tokens are local to one window, independent of record identity.
/// A delayed result cannot restore access after revocation or a newer check.
#[derive(Default)]
pub struct Links {
    data: Sample,
    inspection: Inspection,
    denied: bool,
    pending: bool,
}

impl Links {
    pub fn inspection(&self) -> Inspection {
        self.inspection.clone()
    }

    pub fn is_current(&self, seen: &Inspection) -> bool {
        Rc::ptr_eq(&self.inspection.0, &seen.0)
    }

    pub fn sample(&self) -> Option<&Sample> {
        (!self.denied && !self.checking()).then_some(&self.data)
    }

    pub fn checking(&self) -> bool {
        self.pending
    }

    pub fn revoke(&mut self) {
        self.denied = true;
        self.pending = false;
        self.invalidate();
    }

    pub fn begin_check(&mut self) -> Inspection {
        self.invalidate();
        self.pending = true;
        self.inspection()
    }

    pub fn finish_check(&mut self, ticket: Inspection, permitted: bool) -> bool {
        if !self.checking() || !self.is_current(&ticket) {
            return false;
        }
        self.pending = false;
        self.denied = !permitted;
        self.invalidate();
        true
    }

    pub fn invalidate(&mut self) {
        self.inspection = Inspection::default();
    }

    fn check(&self, seen: &Inspection) -> Result<(), Error> {
        if !self.is_current(seen) {
            return Err(Error::Stale);
        }
        self.sample().ok_or(Error::Unavailable)?;
        Ok(())
    }

    pub fn visit(&mut self, seen: &Inspection, target: Selection) -> Result<(), Error> {
        self.check(seen)?;
        self.data.selected = target;
        self.invalidate();
        Ok(())
    }

    pub fn pin(&mut self, seen: &Inspection) -> Result<(), Error> {
        self.check(seen)?;
        let link = self.data.selected.link().ok_or(Error::Unavailable)?;
        let pins = &mut self.data.pins;
        if let Some(i) = pins.iter().position(|l| l.decision == link.decision) {
            pins.remove(i);
        } else {
            pins.push(link);
        }
        self.invalidate();
        Ok(())
    }

    pub fn correct(
        &mut self,
        seen: &Inspection,
        relation: Relation,
        reason: &str,
    ) -> Result<(), Error> {
        self.check(seen)?;
        let link = self.data.selected.link().ok_or(Error::Unavailable)?;
        if self.data.edits.len() >= MAX_NOTES {
            return Err(Error::Full);
        }
        if relation == self.data.relation(link)
            || !valid_text(reason, NOTE_LIMIT, true)
            || reason.trim().is_empty()
        {
            return Err(Error::Invalid);
        }
        let previous = self
            .data
            .history(link)
            .next_back()
            .map_or(link.original(), |c| c.record);
        self.data.edits.push(Correction {
            record: Record(link.id, previous.1 + 1),
            link,
            relation,
            reason: reason.trim().into(),
            undone: false,
        });
        self.invalidate();
        Ok(())
    }

    pub fn undo(&mut self, seen: &Inspection) -> Result<(), Error> {
        self.check(seen)?;
        let link = self.data.selected.link().ok_or(Error::Unavailable)?;
        let last = self
            .data
            .edits
            .iter_mut()
            .rev()
            .find(|e| e.link == link && !e.undone)
            .ok_or(Error::Unavailable)?;
        last.undone = true;
        self.invalidate();
        Ok(())
    }
}
