// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Window-local interpretation of the checked MAP-05 sample. The identity of
//! each item includes its revision. Neither pins nor choices mutate the sample.
use std::{collections::VecDeque, rc::Rc};

pub mod freshness;
pub mod links;

#[cfg(test)]
mod tests;

pub const MAX_NOTES: usize = 8;
pub const NOTE_LIMIT: usize = 500;
pub const NAME_LIMIT: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Item {
    Gateway,
    Relay,
    Dispatch,
    FirstScan,
    Agent,
    #[default]
    Review,
    Replaced,
    Queue,
    Include,
    Transfer,
    Expiry,
    Incoming,
    Suggestion(NoteId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoteId(usize);

impl NoteId {
    pub fn number(self) -> usize {
        self.0 + 1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Spool,
    Gateway,
    Relay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Statement,
    Alternative,
    Observation,
    Inference,
    Simulation,
    Note,
}

impl Item {
    pub fn record(self) -> Option<(u8, u8)> {
        Some(match self {
            Self::Gateway => (20, 1),
            Self::Relay => (21, 1),
            Self::Dispatch => (22, 1),
            Self::FirstScan => (23, 1),
            Self::Agent => (24, 1),
            Self::Review => (25, 1),
            Self::Replaced => (23, 2),
            Self::Queue => (26, 1),
            Self::Include => (27, 1),
            Self::Transfer => (28, 1),
            Self::Expiry => (29, 1),
            Self::Incoming | Self::Suggestion(_) => return None,
        })
    }

    pub fn basis(self) -> Basis {
        match self {
            Self::Gateway
            | Self::Relay
            | Self::Dispatch
            | Self::Review
            | Self::Queue
            | Self::Expiry => Basis::Statement,
            Self::FirstScan | Self::Replaced | Self::Include => Basis::Inference,
            Self::Agent => Basis::Alternative,
            Self::Transfer => Basis::Observation,
            Self::Incoming => Basis::Simulation,
            Self::Suggestion(_) => Basis::Note,
        }
    }

    pub fn document(self) -> Option<(&'static str, u8, &'static str)> {
        match self.basis() {
            Basis::Statement => Some((
                "review.txt",
                12,
                include_str!("../../mythic-relationships/fixtures/review.txt"),
            )),
            Basis::Observation => Some((
                "observation.txt",
                13,
                include_str!("../../mythic-relationships/fixtures/observation.txt"),
            )),
            Basis::Alternative => Some((
                "alternative.txt",
                16,
                include_str!("../../mythic-relationships/fixtures/alternative.txt"),
            )),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Note {
    pub target: Item,
    pub owner: Owner,
    pub reason: Box<str>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Files {
    #[default]
    Original,
    Renamed,
    Denied,
}

#[derive(Debug, Clone, Copy)]
pub enum Change {
    Files(Files),
    Competitor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Accepted,
    Proposed,
    Suggested,
    Replaced,
    Original,
    Chosen,
    Earlier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Stale,
    Unavailable,
    Invalid,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Excerpts {
    pub historical: bool,
    pub main: &'static str,
    pub header: &'static str,
}

// A fresh identity prevents a delayed click from surviving an A → B → A
// navigation or an access change, even when the same record is on screen.
#[derive(Debug, Clone, Default)]
pub struct Inspection(Rc<()>);

#[derive(Debug)]
pub struct Refresh {
    identity: Rc<()>,
    change: Change,
}

#[derive(Default)]
pub struct Map<V = ()> {
    selected: Item,
    inspection: Inspection,
    previous: VecDeque<(Item, V)>,
    next: Vec<(Item, V)>,
    notes: Vec<Note>,
    choices: Vec<Item>,
    pins: Vec<Item>,
    name: Box<str>,
    files: Files,
    competitor: bool,
    pending: Option<Rc<()>>,
}

impl<V> Map<V> {
    pub fn selected(&self) -> Item {
        self.selected
    }
    pub fn inspection(&self) -> Inspection {
        self.inspection.clone()
    }
    pub fn active(&self) -> Item {
        self.choices.last().copied().unwrap_or(Item::Review)
    }
    pub fn pins(&self) -> &[Item] {
        &self.pins
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn files(&self) -> Files {
        self.files
    }
    pub fn checking(&self) -> bool {
        self.pending.is_some()
    }
    pub fn full(&self) -> bool {
        self.notes.len() == MAX_NOTES
    }

    pub fn contains(&self, item: Item) -> bool {
        match item {
            Item::Incoming => self.competitor,
            Item::Suggestion(id) => id.0 < self.notes.len(),
            _ => true,
        }
    }

    pub fn answers(&self) -> impl Iterator<Item = Item> {
        (0..self.notes.len())
            .rev()
            .map(|i| Item::Suggestion(NoteId(i)))
            .chain(self.competitor.then_some(Item::Incoming))
            .chain([Item::Review, Item::Agent, Item::Replaced])
    }

    pub fn items(&self) -> impl Iterator<Item = Item> {
        self.answers().chain([
            Item::Gateway,
            Item::Relay,
            Item::Dispatch,
            Item::FirstScan,
            Item::Queue,
            Item::Include,
            Item::Transfer,
            Item::Expiry,
        ])
    }

    pub fn note(&self, item: Item) -> Option<&Note> {
        let Item::Suggestion(id) = item else {
            return None;
        };
        self.notes.get(id.0)
    }

    pub fn owner(&self, item: Item) -> Option<Owner> {
        match item {
            Item::Review => Some(Owner::Spool),
            Item::Agent => Some(Owner::Relay),
            Item::FirstScan | Item::Replaced | Item::Incoming => Some(Owner::Gateway),
            _ => self.note(item).map(|n| n.owner),
        }
    }

    pub fn status(&self, item: Item) -> Status {
        if self.choices.contains(&item) {
            return if self.active() == item {
                Status::Chosen
            } else {
                Status::Earlier
            };
        }
        match item {
            Item::Review if self.choices.is_empty() => Status::Accepted,
            Item::Review => Status::Original,
            Item::Replaced => Status::Replaced,
            Item::FirstScan | Item::Agent | Item::Incoming | Item::Suggestion(_) => {
                Status::Suggested
            }
            _ => Status::Proposed,
        }
    }

    pub fn visit(&mut self, item: Item, viewport: V) -> bool {
        if !self.contains(item) || item == self.selected {
            return false;
        }
        if self.previous.len() == 60 {
            self.previous.pop_front();
        }
        self.previous.push_back((self.selected, viewport));
        self.next.clear();
        self.select(item);
        true
    }

    fn select(&mut self, item: Item) {
        self.selected = item;
        self.inspection = Inspection::default();
    }

    pub fn can_travel(&self, forward: bool) -> bool {
        if forward {
            !self.next.is_empty()
        } else {
            !self.previous.is_empty()
        }
    }

    pub fn travel(&mut self, forward: bool, viewport: V) -> Option<V> {
        let here = (self.selected, viewport);
        let (item, saved) = if forward {
            let entry = self.next.pop()?;
            self.previous.push_back(here);
            entry
        } else {
            let entry = self.previous.pop_back()?;
            self.next.push(here);
            entry
        };
        self.select(item);
        Some(saved)
    }

    /// Withhold code immediately. A later check supersedes an outstanding
    /// one. Delivery updates the fixture, never navigation or focus.
    pub fn begin(&mut self, change: Change) -> Refresh {
        let identity = Rc::new(());
        self.pending = Some(identity.clone());
        self.inspection = Inspection::default();
        Refresh { identity, change }
    }

    pub fn finish(&mut self, refresh: Refresh) -> bool {
        if !self
            .pending
            .as_ref()
            .is_some_and(|id| Rc::ptr_eq(id, &refresh.identity))
        {
            return false;
        }
        match refresh.change {
            Change::Files(files) => self.files = files,
            Change::Competitor => self.competitor = true,
        }
        self.pending = None;
        self.inspection = Inspection::default();
        true
    }

    /// The only historical source is the exact pair of bundled, checked
    /// inputs. A renamed path never supplies bytes for an old reference.
    pub fn excerpts(&self) -> Option<Excerpts> {
        if self.checking() || self.files == Files::Denied {
            return None;
        }
        Some(Excerpts {
            historical: self.files == Files::Renamed,
            main: include_str!("../../mythic-relationships/fixtures/include.txt"),
            header: include_str!("../../mythic-relationships/fixtures/header.txt"),
        })
    }

    pub fn unresolved(&self, mut item: Item) -> bool {
        // Notes can refer only to previously appended notes.
        while let Some(note) = self.note(item) {
            item = note.target;
        }
        item.basis() == Basis::Inference && self.files != Files::Original
    }

    pub fn is_current(&self, inspected: &Inspection) -> bool {
        Rc::ptr_eq(&self.inspection.0, &inspected.0)
    }

    fn check(&self, inspected: &Inspection) -> Result<(), Error> {
        if self.checking() || !self.is_current(inspected) {
            return Err(Error::Stale);
        }
        Ok(())
    }

    pub fn set_pins(&mut self, inspected: &Inspection, pins: &[Item]) -> Result<(), Error> {
        self.check(inspected)?;
        if pins.len() > self.items().count()
            || pins
                .iter()
                .enumerate()
                .any(|(i, &p)| !self.contains(p) || pins[..i].contains(&p))
        {
            return Err(Error::Invalid);
        }
        self.pins.clear();
        self.pins.extend_from_slice(pins);
        if pins.is_empty() {
            self.name = Box::default();
        }
        self.inspection = Inspection::default();
        Ok(())
    }

    pub fn rename(&mut self, inspected: &Inspection, name: &str) -> Result<(), Error> {
        self.check(inspected)?;
        if self.pins.is_empty() || !valid_text(name, NAME_LIMIT, false) {
            return Err(Error::Invalid);
        }
        self.name = name.trim().into();
        self.inspection = Inspection::default();
        Ok(())
    }

    pub fn can_suggest(&self) -> bool {
        !self.checking()
            && self.owner(self.selected).is_some()
            && self.selected != Item::Replaced
            && !self.unresolved(self.selected)
            && !self.full()
    }

    pub fn suggest(
        &mut self,
        inspected: &Inspection,
        owner: Owner,
        reason: &str,
    ) -> Result<Item, Error> {
        self.check(inspected)?;
        if self.full() {
            return Err(Error::Full);
        }
        if !self.can_suggest() {
            return Err(Error::Unavailable);
        }
        if Some(owner) == self.owner(self.selected)
            || !valid_text(reason, NOTE_LIMIT, true)
            || reason.trim().is_empty()
        {
            return Err(Error::Invalid);
        }
        let id = NoteId(self.notes.len());
        self.notes.push(Note {
            target: self.selected,
            owner,
            reason: reason.trim().into(),
        });
        self.inspection = Inspection::default();
        Ok(Item::Suggestion(id))
    }

    pub fn can_accept(&self) -> bool {
        !self.checking()
            && !self.unresolved(self.selected)
            && !self.choices.contains(&self.selected)
            && matches!(
                self.selected,
                Item::Agent | Item::Incoming | Item::Suggestion(_)
            )
    }

    pub fn accept(&mut self, inspected: &Inspection) -> Result<(), Error> {
        self.check(inspected)?;
        if !self.can_accept() {
            return Err(Error::Unavailable);
        }
        self.choices.push(self.selected);
        self.inspection = Inspection::default();
        Ok(())
    }

    pub fn undo(&mut self, inspected: &Inspection) -> Result<Item, Error> {
        self.check(inspected)?;
        self.choices.pop().ok_or(Error::Unavailable)?;
        self.inspection = Inspection::default();
        Ok(self.active())
    }
}

pub fn valid_text(text: &str, limit: usize, multiline: bool) -> bool {
    text.len() <= limit.saturating_mul(3)
        && text.encode_utf16().count() <= limit
        && !text.chars().any(|c| {
            (c.is_control() && !(multiline && c == '\n'))
                || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}
