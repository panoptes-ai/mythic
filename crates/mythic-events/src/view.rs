// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Immutable inspection points with one lossy notification per reader.
//! No reader code executes on the worker, even when a reader is waiting.

use crate::Error;
use mythic_audit::{Checkpoint, Reference};
use mythic_runtime::{Event, MAX_EVENTS, Status, TaskId};
use std::sync::{
    Arc, OnceLock, Weak,
    atomic::{AtomicUsize, Ordering},
    mpsc::{self, Receiver, SyncSender, TrySendError},
};

pub const MAX_READERS: usize = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Point {
    pub sequence: u32,
    pub task: TaskId,
    pub record: Reference,
    pub operation: Reference,
    pub status: Status,
}

impl From<&Event> for Point {
    fn from(event: &Event) -> Self {
        Self {
            sequence: event.sequence,
            task: event.task,
            record: event.entry.record,
            operation: event.entry.operation,
            status: event.status,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop {
    Audit,
    Storage(std::io::ErrorKind),
    Retention,
    Integrity,
}

struct Feed {
    history: Checkpoint,
    points: Box<[OnceLock<Point>]>,
    published: AtomicUsize,
    stopped: OnceLock<Stop>,
}

pub(crate) struct Publisher {
    feed: Arc<Feed>,
    readers: Vec<(Weak<()>, SyncSender<()>)>,
}

impl Publisher {
    pub fn new(history: Checkpoint) -> Self {
        Self {
            feed: Arc::new(Feed {
                history,
                points: (0..MAX_EVENTS).map(|_| OnceLock::new()).collect(),
                published: AtomicUsize::new(0),
                stopped: OnceLock::new(),
            }),
            readers: Vec::new(),
        }
    }

    pub fn subscribe(&mut self) -> Result<Reader, Error> {
        self.readers.retain(|(alive, _)| alive.strong_count() != 0);
        if self.readers.len() >= MAX_READERS {
            return Err(Error::Capacity);
        }
        let (notify, wake) = mpsc::sync_channel(1);
        let alive = Arc::new(());
        if self.feed.published.load(Ordering::Acquire) != 0 || self.feed.stopped.get().is_some() {
            notify.try_send(()).map_err(|_| Error::Changed)?;
        }
        self.readers.push((Arc::downgrade(&alive), notify));
        Ok(Reader {
            feed: self.feed.clone(),
            wake,
            _alive: alive,
            seen: 0,
            stopped: false,
        })
    }

    pub fn publish(&mut self, events: &[Event]) -> Result<(), Error> {
        if events.is_empty() {
            return Ok(());
        }
        let start = self.feed.published.load(Ordering::Relaxed);
        let end = start + events.len();
        let slots = self.feed.points.get(start..end).ok_or(Error::Capacity)?;
        for (slot, event) in slots.iter().zip(events) {
            slot.set(Point::from(event)).map_err(|_| Error::Changed)?;
        }
        // Publish a whole acknowledged batch before signalling. A full channel
        // already holds a wakeup, and the receiver reads the newest cursor.
        self.feed.published.store(end, Ordering::Release);
        self.notify();
        Ok(())
    }

    pub fn stop(&mut self, error: Stop) {
        self.feed.stopped.get_or_init(|| error);
        self.notify();
    }

    fn notify(&mut self) {
        self.readers
            .retain(|(_, tx)| !matches!(tx.try_send(()), Err(TrySendError::Disconnected(_))));
    }
}

pub struct Reader {
    feed: Arc<Feed>,
    wake: Receiver<()>,
    _alive: Arc<()>,
    seen: usize,
    stopped: bool,
}

impl Reader {
    /// Wait on a background thread. Closure means the worker is gone or
    /// the stop was observed. It never implies a successful task outcome.
    pub fn recv(&mut self) -> Option<Snapshot<'_>> {
        while !self.stopped && self.wake.recv().is_ok() {
            let stop = self.feed.stopped.get().copied();
            let count = self.feed.published.load(Ordering::Acquire);
            if count == self.seen && stop.is_none() {
                continue;
            }
            let skipped = (count - self.seen).saturating_sub(1);
            self.seen = count;
            self.stopped = stop.is_some();
            return Some(Snapshot {
                history: self.feed.history,
                points: self.feed.points.get(..count)?,
                skipped,
                stop,
            });
        }
        None
    }
}

/// The cursor is frozen while this snapshot is held. Keep a copied point
/// when advancing current support in a separate inspection.
pub struct Snapshot<'a> {
    pub history: Checkpoint,
    points: &'a [OnceLock<Point>],
    pub skipped: usize,
    pub stop: Option<Stop>,
}

impl Snapshot<'_> {
    pub fn cursor(&self) -> usize {
        self.points.len()
    }
    pub fn point(&self, sequence: u32) -> Option<Point> {
        self.points
            .get(sequence.checked_sub(1)? as usize)?
            .get()
            .copied()
    }
    pub fn latest(&self, task: TaskId) -> Option<Point> {
        self.points
            .iter()
            .rev()
            .filter_map(OnceLock::get)
            .find(|p| p.task == task)
            .copied()
    }
}
