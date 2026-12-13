// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Bounded FIFO admission for one serialized RUN-01 simulation.
//! The trusted host owns policy changes and all scheduler calls on the same
//! blocking worker. No view, adapter or repository input can grant authority.

mod envelope;

use mythic_audit::{Checkpoint, History, Id, Reference};
use mythic_enforcement::Policy;
use mythic_runtime::{
    self as runtime, Binding, Command, MAX_EVENTS, MAX_TASKS, Phase, RetentionError, Runtime,
    Stamp, Status, TaskId,
};
use sha2::{Digest, Sha256};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HardLimit {
    MemoryBytes(u64),
    CpuMillis(u64),
}

/// Effective host settings. Revisions increase across changes of source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Budget {
    pub source: Id,
    pub revision: u64,
    pub concurrency: usize,
    pub queue_capacity: usize,
    pub mandatory: Option<HardLimit>,
}

impl Budget {
    fn validate(self) -> Result<(), Error> {
        if let Some(limit) = self.mandatory {
            return Err(Error::Unsupported(limit));
        }
        if self.revision == 0 || self.concurrency > MAX_TASKS || self.queue_capacity > MAX_TASKS {
            return Err(Error::InvalidBudget);
        }
        Ok(())
    }
}

/// A fresh ownership token and complete policy from the trusted host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Authority {
    pub owner: Id,
    pub policy: Policy,
}

pub trait Host {
    /// Look up current authority independently of the submitting job. Return
    /// None on uncertain ownership. Serialize changes through audit and delivery.
    fn current(&self, binding: &Binding, operation: Reference) -> Option<Authority>;

    /// Monotonic time since this worker started, independent of audit timestamps.
    fn now(&self) -> Duration;
}

/// Host-authenticated ticket. An ownership change requires a new token.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub binding: Binding,
    pub owner: Id,
    pub policy_revision: u64,
}

impl Ticket {
    fn resolve(&self, host: &impl Host, operation: Reference) -> Option<Policy> {
        host.current(&self.binding, operation)
            .filter(|current| current.owner == self.owner)
            .map(|current| current.policy)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    InvalidBudget,
    StaleBudget,
    Unsupported(HardLimit),
    Overflow,
    StaleOwner,
    StalePolicy,
    NotQueued,
    Runtime(runtime::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "scheduler {self:?}")
    }
}

impl std::error::Error for Error {}

/// Local disposition. For a dispatched job inspect Runtime::status and events
/// for the authority decision, delivery phase and any rejected commands.
#[derive(Debug, Eq, PartialEq)]
pub enum State {
    Queued,
    Withdrawn,
    StaleOwner,
    StalePolicy,
    FailedToStart(runtime::Error),
    Dispatched,
    AuditLost,
}

/// Bounded public history in submission order. Contains no message bodies.
#[derive(Debug)]
pub struct Job {
    pub ticket: Ticket,
    pub operation: Reference,
    pub submitted_at: Duration,
    pub submitted_under: Budget,
    pub dispatch_budget: Option<Budget>,
    pub state: State,
    /// Frozen on leaving the queue, before any dispatch I/O.
    pub local_wait: Option<Duration>,
    /// One-based order of actual adapter starts only.
    pub start_order: Option<usize>,
    pub reserved: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Metrics {
    pub budget: Budget,
    pub reserved: usize,
    pub queued: usize,
    pub oldest_wait: Option<Duration>,
    pub provider_latency: Option<Duration>,
    pub network_latency: Option<Duration>,
    pub stopped: bool,
}

struct Pending {
    stamp: Stamp,
    request: Box<[u8]>,
    offer: Box<[u8]>,
}

struct Entry {
    job: Job,
    original: Policy,
    dispatch_id: Id,
    fingerprints: [[u8; 32]; 2],
    pending: Option<Pending>,
}

/// Owns the only mutable runtime handle. Never evicts a replay key.
pub struct Scheduler<'a, R> {
    runtime: Runtime<'a, R>,
    budget: Budget,
    entries: Vec<Entry>,
    stopped: bool,
}

impl<'a, R: FnMut(Checkpoint) -> Result<(), RetentionError>> Scheduler<'a, R> {
    /// Start a fresh history with RUN-01's independent checkpoint custodian.
    pub fn new(
        budget: Budget,
        history: &'a mut History,
        genesis: Checkpoint,
        retain: R,
    ) -> Result<Self, Error> {
        budget.validate()?;
        Ok(Self {
            runtime: Runtime::new(history, genesis, retain).map_err(Error::Runtime)?,
            budget,
            entries: Vec::new(),
            stopped: false,
        })
    }

    pub fn runtime(&self) -> &Runtime<'a, R> {
        &self.runtime
    }

    pub fn jobs(&self) -> impl Iterator<Item = &Job> {
        self.entries.iter().map(|entry| &entry.job)
    }

    pub fn job(&self, task: TaskId) -> Option<&Job> {
        self.jobs().find(|job| job.ticket.binding.task == task)
    }

    fn reserved(&self) -> usize {
        self.jobs().filter(|job| job.reserved).count()
    }

    pub fn metrics(&self, host: &impl Host) -> Metrics {
        let mut queued = self
            .jobs()
            .filter(|job| job.state == State::Queued)
            .peekable();
        let oldest_wait = queued
            .peek()
            .map(|job| host.now().saturating_sub(job.submitted_at));
        Metrics {
            budget: self.budget,
            reserved: self.reserved(),
            queued: queued.count(),
            oldest_wait,
            provider_latency: None,
            network_latency: None,
            stopped: self.stopped,
        }
    }

    fn ensure_live(&self) -> Result<(), Error> {
        if self.stopped {
            return Err(Error::Runtime(runtime::Error::Stopped));
        }
        Ok(())
    }

    /// A reduction never preempts existing work. Apply an increase immediately.
    pub fn update(&mut self, host: &impl Host, next: Budget) -> Result<(), Error> {
        self.ensure_live()?;
        next.validate()?;
        if next == self.budget {
            return Ok(());
        }
        if next.revision <= self.budget.revision {
            return Err(Error::StaleBudget);
        }
        self.budget = next;
        self.drain(host)
    }

    /// Accept exactly one immutable exchange per operation revision and task.
    /// An identical retry is a lookup, even at capacity. Inspect Job::state
    /// for failures discovered during drain, including full RUN-01 validation.
    pub fn submit(
        &mut self,
        host: &impl Host,
        ticket: Ticket,
        stamp: Stamp,
        request: &[u8],
        offer: &[u8],
    ) -> Result<&Job, Error> {
        self.ensure_live()?;
        let operation = envelope::operation(request, offer).map_err(Error::Runtime)?;
        let task = ticket.binding.task;
        let fingerprints = [Sha256::digest(request).into(), Sha256::digest(offer).into()];
        if let Some(entry) = self.entries.iter().find(|entry| {
            entry.job.ticket.binding.task == task
                || entry.job.operation == operation
                || entry.dispatch_id == stamp.command_id
        }) {
            if entry.job.ticket != ticket
                || entry.fingerprints != fingerprints
                || entry.dispatch_id != stamp.command_id
            {
                return Err(Error::Runtime(runtime::Error::Conflict));
            }
            return self
                .job(task)
                .ok_or(Error::Runtime(runtime::Error::UnknownTask));
        }
        if self
            .runtime
            .events()
            .iter()
            .any(|e| e.entry.record.id == stamp.command_id)
        {
            return Err(Error::Runtime(runtime::Error::Conflict));
        }
        if self.entries.len() == MAX_TASKS {
            return Err(Error::Runtime(runtime::Error::Capacity));
        }
        if self.reserved() >= self.budget.concurrency
            && self.entries.iter().filter(|e| e.pending.is_some()).count()
                >= self.budget.queue_capacity
        {
            return Err(Error::Overflow);
        }
        let original = ticket.resolve(host, operation).ok_or(Error::StaleOwner)?;
        if original.revision != ticket.policy_revision {
            return Err(Error::StalePolicy);
        }
        self.entries.push(Entry {
            job: Job {
                ticket,
                operation,
                submitted_at: host.now(),
                submitted_under: self.budget,
                dispatch_budget: None,
                state: State::Queued,
                local_wait: None,
                start_order: None,
                reserved: false,
            },
            original,
            dispatch_id: stamp.command_id,
            fingerprints,
            pending: Some(Pending {
                stamp,
                request: request.into(),
                offer: offer.into(),
            }),
        });
        self.drain(host)?;
        self.entries
            .last()
            .map(|entry| &entry.job)
            .ok_or(Error::Runtime(runtime::Error::UnknownTask))
    }

    /// Withdraw before dispatch. Once dispatched, use Cancel then wait for
    /// ConfirmCancellation. A late withdrawal cannot release a live slot.
    pub fn withdraw(&mut self, host: &impl Host, task: TaskId, owner: Id) -> Result<(), Error> {
        self.ensure_live()?;
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.job.ticket.binding.task == task)
            .ok_or(Error::Runtime(runtime::Error::UnknownTask))?;
        let job = &mut entry.job;
        if job.ticket.owner != owner {
            return Err(Error::StaleOwner);
        }
        job.ticket
            .resolve(host, job.operation)
            .ok_or(Error::StaleOwner)?;
        if job.state == State::Withdrawn {
            return Ok(());
        }
        if entry.pending.take().is_none() {
            return Err(Error::NotQueued);
        }
        job.local_wait = Some(host.now().saturating_sub(job.submitted_at));
        job.state = State::Withdrawn;
        Ok(())
    }

    fn drain(&mut self, host: &impl Host) -> Result<(), Error> {
        let mut free = self.budget.concurrency.saturating_sub(self.reserved());
        // Stable insertion order is also the FIFO. Failed launches consume
        // no capacity, so a bad head cannot strand a valid follower.
        for entry in &mut self.entries {
            if free == 0 {
                break;
            }
            let Some(pending) = entry.pending.take() else {
                continue;
            };
            let job = &mut entry.job;
            job.local_wait = Some(host.now().saturating_sub(job.submitted_at));
            let Some(current) = job.ticket.resolve(host, job.operation) else {
                job.state = State::StaleOwner;
                continue;
            };
            if current != entry.original {
                job.state = State::StalePolicy;
                continue;
            }
            job.dispatch_budget = Some(self.budget);
            let starts = self.runtime.adapter().starts;
            match self.runtime.dispatch(
                job.ticket.binding,
                pending.stamp,
                &pending.request,
                &pending.offer,
                &current,
            ) {
                Ok(_) => {
                    job.state = State::Dispatched;
                    if self.runtime.adapter().starts > starts {
                        job.start_order = Some(self.runtime.adapter().starts);
                        job.reserved = true;
                        free -= 1;
                    }
                }
                Err(error) if audit_lost(&error) => {
                    job.state = State::AuditLost;
                    job.reserved = true;
                    self.stopped = true;
                    return Err(Error::Runtime(error));
                }
                Err(error) => job.state = State::FailedToStart(error),
            }
        }
        Ok(())
    }

    /// Refresh ownership and policy on every active command, including Observe.
    /// Only confirmed terminal phases can retire a delivered reservation.
    pub fn send(
        &mut self,
        host: &impl Host,
        task: TaskId,
        owner: Id,
        stamp: Stamp,
        command: Command,
    ) -> Result<Status, Error> {
        self.ensure_live()?;
        if command == Command::Dispatch
            || self
                .entries
                .iter()
                .any(|e| e.dispatch_id == stamp.command_id)
        {
            return Err(Error::Runtime(runtime::Error::Conflict));
        }
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.job.ticket.binding.task == task)
            .ok_or(Error::Runtime(runtime::Error::UnknownTask))?;
        let job = &mut entry.job;
        if owner != job.ticket.owner || job.state == State::StaleOwner {
            return Err(Error::StaleOwner);
        }
        let status = self
            .runtime
            .status(task)
            .ok_or(Error::Runtime(runtime::Error::UnknownTask))?;
        if !has_history_room(
            self.runtime.events(),
            task,
            stamp.command_id,
            status,
            command,
        ) {
            return Err(Error::Runtime(runtime::Error::Capacity));
        }
        let Some(current) = job.ticket.resolve(host, job.operation) else {
            if job.reserved {
                job.state = State::StaleOwner;
            }
            return Err(Error::StaleOwner);
        };
        let result = self.runtime.send(task, stamp, command, &current);
        if let Err(error) = &result {
            self.stopped = audit_lost(error);
        }
        let status = result.map_err(Error::Runtime)?;
        if job.reserved
            && matches!(
                status.phase,
                Phase::Completed | Phase::Failed | Phase::Cancelled
            )
        {
            job.reserved = false;
            self.drain(host)?;
        }
        Ok(status)
    }
}

fn audit_lost(error: &runtime::Error) -> bool {
    matches!(
        error,
        runtime::Error::Audit(_) | runtime::Error::Retention | runtime::Error::Stopped
    )
}

// Reserve one dispatch, recovery, observation, cancellation and terminal
// event per task. Only forward progress and append-free retries fit here.
fn has_history_room(
    events: &[runtime::Event],
    task: TaskId,
    id: Id,
    status: Status,
    command: Command,
) -> bool {
    if events.len() < MAX_EVENTS - 5 * MAX_TASKS || events.iter().any(|e| e.entry.record.id == id) {
        return true;
    }
    let Phase::Active {
        connected,
        cancelling,
    } = status.phase
    else {
        return false;
    };
    match command {
        Command::Recover => !connected,
        Command::Cancel => !cancelling,
        Command::ConfirmCancellation => connected && cancelling,
        Command::Fail => connected,
        Command::Observe => connected && !cancelling && !status.observed,
        Command::Evidence(reference) => {
            connected
                && !cancelling
                && status.observed
                && events
                    .iter()
                    .any(|e| e.task == task && e.entry.required_evidence == reference)
        }
        _ => false,
    }
}
