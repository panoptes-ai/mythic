// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! RUN-01. One worker serializes authenticated commands, current host policy
//! and a deterministic, in-process graph simulation. See README for custody.

mod input;
mod journal;

use input::Validated;
use journal::Journal;
use mythic_audit::{self as audit, Checkpoint, Id, ObservedAt, Reference};
use mythic_enforcement::{Decision, Denial, Outcome, Policy};

/// Full histories apply backpressure. Replay keys are never evicted.
pub const MAX_TASKS: usize = 256;
pub const MAX_EVENTS: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaskId(pub Id);

/// Authenticated initiating actor and immutable host references.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Binding {
    pub task: TaskId,
    pub actor: Id,
    pub intent: Reference,
    pub contract: Reference,
}

/// One host-assigned command identity per observation. Reuse on retry.
pub struct Stamp {
    pub command_id: Id,
    pub observed_at: ObservedAt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Dispatch,
    Observe,
    Recheck,
    Cancel,
    ConfirmCancellation,
    Disconnect,
    Recover,
    Fail,
    Evidence(Reference),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Active { connected: bool, cancelling: bool },
    Completed,
    Failed,
    Cancelled,
    Denied,
    Revoked,
    Unsupported,
    Interrupted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Status {
    pub phase: Phase,
    /// One simulated observation at most, even across reconnects.
    pub observed: bool,
}

impl Status {
    pub fn cancellation_pending(self) -> bool {
        matches!(
            self.phase,
            Phase::Active {
                cancelling: true,
                ..
            }
        )
    }

    /// Absence of a confirmed terminal result is always unknown.
    pub fn outcome(self) -> audit::Outcome {
        match self.phase {
            Phase::Completed => audit::Outcome::Success,
            Phase::Failed => audit::Outcome::Failure,
            Phase::Cancelled => audit::Outcome::Cancelled,
            _ => audit::Outcome::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rejection {
    Terminal,
    Disconnected,
    AlreadyConnected,
    CancellationPending,
    CancellationNotRequested,
    MissingObservation,
    WrongEvidence,
    StalePolicy,
}

/// The command ID is `entry.record.id` (one command, one record at revision 1).
/// Sequence is the one-based position in the independently anchored history.
#[derive(Debug)]
pub struct Event {
    pub sequence: u32,
    pub task: TaskId,
    pub command: Command,
    pub entry: audit::Entry,
    pub policy_revision: u64,
    pub missing: Option<String>,
    pub status: Status,
    pub rejection: Option<Rejection>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Malformed,
    UnsupportedVersion,
    Conflict,
    UnknownTask,
    Rejected(Rejection),
    Capacity,
    Audit(audit::AuditError),
    Retention,
    Stopped,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "runtime {self:?}")
    }
}

impl std::error::Error for Error {}

#[derive(Debug)]
pub struct RetentionError;

struct Task {
    binding: Binding,
    exchange: Validated,
    original: Policy,
    status: Status,
}

/// The fixed graph simulation only counts starts, observations and cancel
/// requests. Only the runtime can deliver work to this adapter.
#[derive(Default, Debug)]
pub struct FakeAdapter {
    pub starts: usize,
    pub observations: usize,
    pub cancellation_requests: usize,
}

impl FakeAdapter {
    fn deliver(&mut self, previous: Option<Status>, next: Status) {
        if previous.is_none() && matches!(next.phase, Phase::Active { .. }) {
            self.starts += 1;
        }
        if next.observed && previous.is_some_and(|s| !s.observed) {
            self.observations += 1;
        }
        if next.cancellation_pending() && !previous.is_some_and(Status::cancellation_pending) {
            self.cancellation_requests += 1;
        }
    }
}

/// Serialized owner of all jobs in one fresh simulation. Calls block on audit I/O.
pub struct Runtime<'a, R> {
    adapter: FakeAdapter,
    tasks: Vec<Task>,
    journal: Journal<'a, R>,
}

impl<'a, R: FnMut(Checkpoint) -> Result<(), RetentionError>> Runtime<'a, R> {
    /// Supply a fresh SEC-03 store. The trusted callback must independently
    /// retain the entire genesis and each subsequent checkpoint before returning.
    pub fn new(
        history: &'a mut audit::History,
        genesis: Checkpoint,
        retain: R,
    ) -> Result<Self, Error> {
        Ok(Self {
            adapter: FakeAdapter::default(),
            tasks: Vec::new(),
            journal: Journal::new(history, genesis, retain)?,
        })
    }

    /// Inspect delivery counts independently of attempted commands.
    pub fn adapter(&self) -> &FakeAdapter {
        &self.adapter
    }

    /// Only acknowledged events, in append order.
    pub fn events(&self) -> &[Event] {
        &self.journal.events
    }

    /// Report interrupted work when audit custody is lost. Historical events stay immutable.
    pub fn status(&self, id: TaskId) -> Option<Status> {
        let mut status = self.tasks.iter().find(|t| t.binding.task == id)?.status;
        if self.journal.stopped() && matches!(status.phase, Phase::Active { .. }) {
            status.phase = Phase::Interrupted;
        }
        Some(status)
    }

    /// Validate both messages before binding any identities. The caller keeps
    /// the original bytes. A changed job cannot take over an operation revision.
    pub fn dispatch(
        &mut self,
        binding: Binding,
        stamp: Stamp,
        request: &[u8],
        offer: &[u8],
        current: &Policy,
    ) -> Result<Status, Error> {
        let exchange = Validated::parse(request, offer)?;
        if let Some(task) = self.tasks.iter().find(|task| {
            task.binding.task == binding.task
                || task.exchange.operation.audit == exchange.operation.audit
        }) {
            if task.binding != binding || task.exchange.fingerprint != exchange.fingerprint {
                return Err(Error::Conflict);
            }
            return self.send(binding.task, stamp, Command::Dispatch, current);
        }
        self.journal
            .check(binding.task, stamp.command_id, Command::Dispatch)?;
        if self.tasks.len() >= MAX_TASKS {
            return Err(Error::Capacity);
        }

        let decision = exchange.check(current);
        let phase = admission(decision).unwrap_or(Phase::Active {
            connected: true,
            cancelling: false,
        });
        let status = Status {
            phase,
            observed: false,
        };
        let task = Task {
            binding,
            exchange,
            original: *current,
            status,
        };
        self.journal
            .append(&task, stamp, Command::Dispatch, decision, status, None)?;
        self.adapter.deliver(None, status);
        self.tasks.push(task);
        Ok(status)
    }

    /// Submit a host-bound command to an existing exchange. Dispatch here is
    /// only a retry. Serialize policy changes with this call on the owner.
    pub fn send(
        &mut self,
        id: TaskId,
        stamp: Stamp,
        command: Command,
        current: &Policy,
    ) -> Result<Status, Error> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.binding.task == id)
            .ok_or(Error::UnknownTask)?;
        if self.journal.check(id, stamp.command_id, command)? {
            return Ok(task.status);
        }
        let decision = task.exchange.check(current);
        let mut next = task.status;
        let rejection = advance(
            &mut next,
            command,
            task.exchange.evidence,
            decision,
            current == &task.original,
        )
        .err();
        self.journal
            .append(task, stamp, command, decision, next, rejection)?;
        self.adapter.deliver(Some(task.status), next);
        task.status = next;
        match rejection {
            Some(reason) => Err(Error::Rejected(reason)),
            None => Ok(next),
        }
    }
}

fn admission(decision: Decision) -> Option<Phase> {
    match decision.outcome {
        Outcome::Allowed => None,
        Outcome::Denied(Denial::Revoked) => Some(Phase::Revoked),
        Outcome::Denied(_) => Some(Phase::Denied),
        Outcome::MissingGuarantee(_) | Outcome::InsufficientEnforcement => Some(Phase::Unsupported),
        Outcome::Unknown => Some(Phase::Interrupted),
    }
}

// The fake adapter only records a graph observation. No provider claim or
// historical decision is capable of starting it or changing host authority.
fn advance(
    status: &mut Status,
    command: Command,
    evidence: Reference,
    decision: Decision,
    same_policy: bool,
) -> Result<(), Rejection> {
    use Command::*;
    use Rejection::*;

    let Phase::Active {
        connected,
        cancelling,
    } = &mut status.phase
    else {
        return if command == Dispatch || (command == Cancel && status.phase == Phase::Cancelled) {
            Ok(())
        } else {
            Err(Terminal)
        };
    };

    if let Some(blocked) = admission(decision) {
        status.phase = blocked;
        return Ok(());
    }
    if !same_policy {
        status.phase = Phase::Interrupted;
        return Err(StalePolicy);
    }

    match command {
        Dispatch | Recheck => (),
        Cancel => *cancelling = true,
        Disconnect => *connected = false,
        Recover if *connected => return Err(AlreadyConnected),
        Recover => *connected = true,
        _ if !*connected => return Err(Disconnected),
        ConfirmCancellation if !*cancelling => return Err(CancellationNotRequested),
        ConfirmCancellation => status.phase = Phase::Cancelled,
        Fail => status.phase = Phase::Failed,
        Observe | Evidence(_) if *cancelling => return Err(CancellationPending),
        Observe => status.observed = true,
        Evidence(_) if !status.observed => return Err(MissingObservation),
        Evidence(actual) if actual != evidence => return Err(WrongEvidence),
        Evidence(_) => status.phase = Phase::Completed,
    }
    Ok(())
}
