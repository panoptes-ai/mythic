// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Durable RUN-01 lifecycle events, independent of view delivery. See the
//! crate README for checkpoint custody, backpressure and recovery limits.

mod journal;
mod view;
pub use journal::{Anchor, Replay};
pub use view::{MAX_READERS, Point, Reader, Snapshot, Stop};

use mythic_audit::{Checkpoint, History, Id};
use mythic_runtime::{Command, RetentionError, Stamp, Status, TaskId};
use mythic_scheduler::{self as scheduler, Budget, Host, Job, Metrics, Scheduler, Ticket};
use std::{cell::Cell, fs::File, io, rc::Rc};

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Scheduler(scheduler::Error),
    Audit(mythic_audit::AuditError),
    UnsafeStore,
    Busy,
    Changed,
    Unverified,
    Capacity,
    Retention,
    Io(io::ErrorKind),
    Stopped,
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value.kind())
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "event stream {self:?}")
    }
}
impl std::error::Error for Error {}

type Engine<'a> = Scheduler<'a, Box<dyn FnMut(Checkpoint) -> Result<(), RetentionError> + 'a>>;

/// Construct and drive this single owner on a blocking thread. Only readers
/// cross threads. The two trusted callbacks must retain whole anchors in order.
pub struct Worker<'a> {
    scheduler: Engine<'a>,
    audit: Rc<Cell<Checkpoint>>,
    journal: journal::Journal<'a>,
    views: view::Publisher,
    stopped: bool,
}

impl<'a> Worker<'a> {
    pub fn create(
        directory: &File,
        history: &'a mut History,
        genesis: Checkpoint,
        budget: Budget,
        mut retain_audit: impl FnMut(Checkpoint) -> Result<(), RetentionError> + 'a,
        retain_stream: impl FnMut(Anchor) -> Result<(), RetentionError> + 'a,
    ) -> Result<Self, Error> {
        let audit = Rc::new(Cell::new(genesis));
        let head = Rc::clone(&audit);
        let retain = move |next| {
            retain_audit(next)?;
            head.set(next);
            Ok(())
        };
        let scheduler = Scheduler::new(
            budget,
            history,
            genesis,
            Box::new(retain) as Box<dyn FnMut(Checkpoint) -> Result<(), RetentionError>>,
        )
        .map_err(Error::Scheduler)?;
        let journal = journal::Journal::create(directory, genesis, retain_stream)?;
        Ok(Self {
            scheduler,
            audit,
            journal,
            views: view::Publisher::new(genesis),
            stopped: false,
        })
    }

    pub fn subscribe(&mut self) -> Result<Reader, Error> {
        self.views.subscribe()
    }
    pub fn anchor(&self) -> Anchor {
        self.journal.head
    }
    pub fn job(&self, task: TaskId) -> Option<&Job> {
        self.scheduler.job(task)
    }
    pub fn metrics(&self, host: &impl Host) -> Metrics {
        let mut metrics = self.scheduler.metrics(host);
        metrics.stopped |= self.stopped;
        metrics
    }

    pub fn submit(
        &mut self,
        host: &impl Host,
        ticket: Ticket,
        stamp: Stamp,
        request: &[u8],
        offer: &[u8],
    ) -> Result<(), Error> {
        self.apply(host, |scheduler| {
            scheduler
                .submit(host, ticket, stamp, request, offer)
                .map(|_| ())
        })
    }

    pub fn withdraw(&mut self, host: &impl Host, task: TaskId, owner: Id) -> Result<(), Error> {
        self.apply(host, |scheduler| scheduler.withdraw(host, task, owner))
    }

    pub fn update(&mut self, host: &impl Host, budget: Budget) -> Result<(), Error> {
        self.apply(host, |scheduler| scheduler.update(host, budget))
    }

    pub fn send(
        &mut self,
        host: &impl Host,
        task: TaskId,
        owner: Id,
        stamp: Stamp,
        command: Command,
    ) -> Result<Status, Error> {
        self.apply(host, |scheduler| {
            scheduler.send(host, task, owner, stamp, command)
        })
    }

    fn apply<T>(
        &mut self,
        host: &impl Host,
        action: impl FnOnce(&mut Engine<'a>) -> Result<T, scheduler::Error>,
    ) -> Result<T, Error> {
        if self.stopped {
            return Err(Error::Stopped);
        }
        self.stopped = true;
        let result = action(&mut self.scheduler);
        // A rejected command can append. So can a queue drain that fails
        // after an earlier completion. Never short-circuit on the result.
        if let Err(error) = self.capture() {
            self.views.stop(match error {
                Error::Io(kind) => Stop::Storage(kind),
                Error::Retention => Stop::Retention,
                _ => Stop::Integrity,
            });
            return Err(error);
        }
        self.stopped = self.scheduler.metrics(host).stopped;
        if self.stopped {
            self.views.stop(Stop::Audit)
        }
        result.map_err(Error::Scheduler)
    }

    fn capture(&mut self) -> Result<(), Error> {
        let start = self.anchor().count() as usize;
        let events = self
            .scheduler
            .runtime()
            .events()
            .get(start..)
            .ok_or(Error::Changed)?;
        self.journal.append(events, self.audit.get())?;
        self.views.publish(events)
    }
}
