// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

use mythic_audit::{Checkpoint, History, Id, ObservedAt, Reason, Reference};
use mythic_enforcement::{self as sec, Adoption, Effect, Policy, Scope};
use mythic_runtime::{self as rt, Binding, Command, Phase, RetentionError, Stamp, TaskId};
use mythic_scheduler::{Authority, Budget, Error, HardLimit, Host, Scheduler, State, Ticket};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    os::unix::fs::PermissionsExt,
    sync::{Barrier, Mutex},
    thread,
    time::Duration,
};

fn id(n: u32) -> Id {
    Id::try_from(format!("urn:uuid:00000000-0000-4000-8000-{n:012x}").as_str()).unwrap()
}

fn reference(n: u32) -> Reference {
    Reference {
        id: id(n),
        revision: 1,
    }
}

fn task(n: u32) -> TaskId {
    TaskId(id(100_000 + n))
}

fn ticket(n: u32) -> Ticket {
    Ticket {
        binding: Binding {
            task: task(n),
            actor: id(10),
            intent: reference(11),
            contract: reference(12),
        },
        owner: id(13),
        policy_revision: 7,
    }
}

fn stamp(n: u32) -> Stamp {
    Stamp {
        command_id: id(200_000 + n),
        observed_at: ObservedAt::try_from("2026-12-13T00:00:00Z").unwrap(),
    }
}

fn budget(revision: u64, concurrency: usize, queue_capacity: usize) -> Budget {
    Budget {
        source: id(14),
        revision,
        concurrency,
        queue_capacity,
        mandatory: None,
    }
}

fn authority() -> Authority {
    Authority {
        owner: id(13),
        policy: Policy {
            revision: 7,
            adoption: Adoption::Current {
                authority: sec::Reference {
                    id: 0x4000_8000_0000_0000_0002,
                    revision: 1,
                },
                effect: Effect::Observe,
                scope: Scope::READ,
            },
            user: Some(Scope::READ),
            project: Some(Scope::READ),
            task: Some(Scope::READ),
        },
    }
}

#[derive(Default)]
struct Clock {
    millis: u64,
    change: Option<(TaskId, Option<Authority>)>,
}

impl Host for Clock {
    fn current(&self, binding: &Binding, _: Reference) -> Option<Authority> {
        match self.change {
            Some((task, current)) if binding.task == task => current,
            _ => Some(authority()),
        }
    }

    fn now(&self) -> Duration {
        Duration::from_millis(self.millis)
    }
}

type Worker<'a> =
    Scheduler<'a, Box<dyn FnMut(Checkpoint) -> Result<(), RetentionError> + Send + 'a>>;

struct Store {
    history: History,
    head: Checkpoint,
    fail_at: Option<u32>,
    _temp: tempfile::TempDir,
}

impl Store {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let (history, head) = History::create(&File::open(temp.path()).unwrap(), id(15)).unwrap();
        Self {
            history,
            head,
            fail_at: None,
            _temp: temp,
        }
    }

    fn start(&mut self, limits: Budget) -> Result<Worker<'_>, Error> {
        Scheduler::new(
            limits,
            &mut self.history,
            self.head,
            Box::new(|next: Checkpoint| {
                if Some(next.count()) == self.fail_at {
                    return Err(RetentionError);
                }
                self.head = next;
                Ok(())
            }),
        )
    }
}

const TRACES: &str = include_str!("../../../fixtures/mythic-execution/v0/traces.json");

fn messages(name: &str, revision: u32) -> (String, String) {
    let mut traces: Value = serde_json::from_str(TRACES).unwrap();
    let trace = &mut traces[name];
    trace["request"]["operation"]["revision"] = json!(revision);
    (trace["request"].to_string(), trace["offer"].to_string())
}

fn submit(worker: &mut Worker, host: &Clock, n: u32) -> Result<(), Error> {
    let (request, offer) = messages("completed", n);
    worker
        .submit(
            host,
            ticket(n),
            stamp(n),
            request.as_bytes(),
            offer.as_bytes(),
        )
        .map(|_| ())
}

fn send(
    worker: &mut Worker,
    host: &Clock,
    n: u32,
    seq: u32,
    command: Command,
) -> Result<Phase, Error> {
    worker
        .send(host, task(n), id(13), stamp(100_000 + seq), command)
        .map(|s| s.phase)
}

#[test]
fn lowering_limits_preserves_work_until_connected_cancellation_is_confirmed() {
    let host = Clock::default();
    let mut store = Store::new();
    let mut worker = store.start(budget(1, 2, 1)).unwrap();
    for n in 1..=3 {
        submit(&mut worker, &host, n).unwrap();
    }
    assert_eq!(submit(&mut worker, &host, 4), Err(Error::Overflow));
    worker.update(&host, budget(2, 1, 0)).unwrap();
    send(&mut worker, &host, 1, 1, Command::Observe).unwrap();
    send(&mut worker, &host, 1, 2, Command::Evidence(reference(3))).unwrap();
    send(&mut worker, &host, 2, 3, Command::Cancel).unwrap();
    send(&mut worker, &host, 2, 4, Command::Disconnect).unwrap();
    assert_eq!(
        send(&mut worker, &host, 2, 5, Command::ConfirmCancellation),
        Err(Error::Runtime(rt::Error::Rejected(
            rt::Rejection::Disconnected
        )))
    );
    assert_eq!(worker.metrics(&host).reserved, 1);
    assert_eq!(worker.job(task(3)).unwrap().state, State::Queued);
    assert_eq!(submit(&mut worker, &host, 4), Err(Error::Overflow));
    send(&mut worker, &host, 2, 6, Command::Recover).unwrap();
    for _ in 0..2 {
        assert_eq!(
            send(&mut worker, &host, 2, 7, Command::ConfirmCancellation),
            Ok(Phase::Cancelled)
        );
    }
    assert_eq!(worker.job(task(3)).unwrap().start_order, Some(3));
    assert_eq!(worker.runtime().adapter().starts, 3);
    assert_eq!(worker.metrics(&host).reserved, 1);
}

#[test]
fn raising_capacity_drains_without_view_reads_and_attributes_local_wait() {
    let mut host = Clock::default();
    let mut store = Store::new();
    let original = budget(1, 0, 2);
    let mut worker = store.start(original).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    host.millis = 5;
    submit(&mut worker, &host, 2).unwrap();
    host.millis = 17;
    let metrics = worker.metrics(&host);
    assert_eq!(metrics.oldest_wait, Some(host.now()));
    assert_eq!(
        (metrics.provider_latency, metrics.network_latency),
        (None, None)
    );
    let next = Budget {
        source: id(16),
        ..budget(2, 2, 0)
    };
    worker.update(&host, next).unwrap();
    assert_eq!(worker.runtime().adapter().starts, 2);
    assert_eq!(worker.job(task(1)).unwrap().local_wait, Some(host.now()));
    let second = worker.job(task(2)).unwrap();
    assert_eq!(second.local_wait, Some(Duration::from_millis(12)));
    assert_eq!(
        (second.submitted_under, second.dispatch_budget),
        (original, Some(next))
    );
    assert_eq!(worker.metrics(&host).oldest_wait, None);
    assert_eq!(worker.update(&host, original), Err(Error::StaleBudget));
    assert_eq!(
        worker.update(&host, budget(2, 3, 0)),
        Err(Error::StaleBudget)
    );
    assert_eq!(worker.metrics(&host).budget, next);
}

#[test]
fn invalid_and_unenforceable_budgets_never_dispatch() {
    let mut store = Store::new();
    let host = Clock::default();
    let invalid = budget(1, rt::MAX_TASKS + 1, 0);
    assert!(matches!(store.start(invalid), Err(Error::InvalidBudget)));
    let limit = HardLimit::MemoryBytes(1 << 20);
    let unsupported = Budget {
        mandatory: Some(limit),
        ..budget(2, 1, 1)
    };
    assert!(matches!(store.start(unsupported), Err(Error::Unsupported(l)) if l == limit));
    let mut worker = store.start(budget(1, 0, 1)).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    assert_eq!(
        worker.update(&host, unsupported),
        Err(Error::Unsupported(limit))
    );
    assert_eq!(worker.metrics(&host).queued, 1);
    assert!(worker.runtime().events().is_empty());
}

#[test]
fn queue_barrier_fences_changed_authority_even_if_revision_was_reused() {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../fixtures/mythic-authority/v0/cases.json"
    ))
    .unwrap();
    for name in ["revoked", "project-changed-while-queued"] {
        let case = &cases["cases"][name];
        let trace = case["input"]["trace"].as_str().unwrap_or("completed");
        let (request, offer) = messages(trace, 1);
        let mut host = Clock::default();
        let mut store = Store::new();
        let mut worker = store.start(budget(1, 0, 3)).unwrap();
        worker
            .submit(
                &host,
                ticket(1),
                stamp(1),
                request.as_bytes(),
                offer.as_bytes(),
            )
            .unwrap();
        submit(&mut worker, &host, 2).unwrap();
        let mut changed = authority();
        let before_effect = &case["before_effect"];
        if before_effect == &json!({"adoption":"revoked"}) {
            changed.policy.adoption = Adoption::Revoked;
            changed.policy.revision += 1;
        } else {
            assert_eq!(before_effect, &json!({"project":[]}));
            changed.policy.project = Some(Scope::EMPTY);
        }
        host.change = Some((task(1), Some(changed)));
        worker.update(&host, budget(2, 1, 3)).unwrap();
        assert_eq!(worker.job(task(1)).unwrap().state, State::StalePolicy);
        assert_eq!(worker.runtime().status(task(1)), None);
        assert_eq!(worker.job(task(2)).unwrap().start_order, Some(1));
    }
}

#[test]
fn ownership_loss_before_start_or_observation_is_permanent() {
    let mut store = Store::new();
    let mut host = Clock::default();
    let mut worker = store.start(budget(1, 1, 2)).unwrap();
    for n in 1..=3 {
        submit(&mut worker, &host, n).unwrap();
    }
    host.change = Some((
        task(2),
        Some(Authority {
            owner: id(18),
            ..authority()
        }),
    ));
    send(&mut worker, &host, 1, 1, Command::Fail).unwrap();
    assert_eq!(worker.job(task(2)).unwrap().state, State::StaleOwner);
    host.change = Some((task(3), None));
    assert_eq!(
        send(&mut worker, &host, 3, 2, Command::Observe),
        Err(Error::StaleOwner)
    );
    host.change = None;
    assert_eq!(
        send(&mut worker, &host, 3, 3, Command::Observe),
        Err(Error::StaleOwner)
    );
    assert_eq!(worker.runtime().adapter().observations, 0);
    assert_eq!(worker.metrics(&host).reserved, 1);
}

#[test]
fn recheck_before_effect_records_revocation_without_proving_termination() {
    let mut store = Store::new();
    let mut host = Clock::default();
    let mut worker = store.start(budget(1, 1, 1)).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    submit(&mut worker, &host, 2).unwrap();
    let mut revoked = authority();
    revoked.policy.revision += 1;
    revoked.policy.adoption = Adoption::Revoked;
    host.change = Some((task(1), Some(revoked)));
    assert_eq!(
        send(&mut worker, &host, 1, 1, Command::Observe),
        Ok(Phase::Revoked)
    );
    let event = worker.runtime().events().last().unwrap();
    assert_eq!(
        (event.policy_revision, event.entry.decision.reason),
        (8, Reason::Revoked)
    );
    assert_eq!(worker.runtime().adapter().observations, 0);
    assert_eq!(worker.metrics(&host).reserved, 1);
    assert_eq!(worker.job(task(2)).unwrap().state, State::Queued);
}

#[test]
fn withdrawing_from_the_queue_fences_replays_and_preserves_the_next_job() {
    let host = Clock::default();
    let mut store = Store::new();
    let mut worker = store.start(budget(1, 1, 1)).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    submit(&mut worker, &host, 2).unwrap();
    assert_eq!(
        worker.withdraw(&host, task(1), id(13)),
        Err(Error::NotQueued)
    );
    assert_eq!(
        worker.withdraw(&host, task(2), id(99)),
        Err(Error::StaleOwner)
    );
    worker.withdraw(&host, task(2), id(13)).unwrap();
    submit(&mut worker, &host, 3).unwrap();
    submit(&mut worker, &host, 2).unwrap();
    send(&mut worker, &host, 1, 1, Command::Fail).unwrap();
    assert_eq!(worker.job(task(2)).unwrap().state, State::Withdrawn);
    assert_eq!(worker.job(task(3)).unwrap().start_order, Some(2));
}

#[test]
fn audit_loss_during_release_or_next_dispatch_stops_admission() {
    for fail_at in [2, 3] {
        let host = Clock::default();
        let mut store = Store::new();
        store.fail_at = Some(fail_at);
        let mut worker = store.start(budget(1, 1, 2)).unwrap();
        for n in 1..=3 {
            submit(&mut worker, &host, n).unwrap();
        }
        assert_eq!(
            send(&mut worker, &host, 1, 1, Command::Fail),
            Err(Error::Runtime(rt::Error::Retention))
        );
        assert!(worker.metrics(&host).stopped);
        assert_eq!(worker.metrics(&host).reserved, 1);
        if fail_at == 2 {
            assert_eq!(
                worker.runtime().status(task(1)).unwrap().phase,
                Phase::Interrupted
            );
        } else {
            assert_eq!(worker.job(task(2)).unwrap().state, State::AuditLost);
        }
        assert_eq!(
            worker.update(&host, budget(2, 4, 2)),
            Err(Error::Runtime(rt::Error::Stopped))
        );
        assert_eq!(
            submit(&mut worker, &host, 4),
            Err(Error::Runtime(rt::Error::Stopped))
        );
        assert_eq!(worker.runtime().adapter().starts, 1);
    }
}

#[test]
fn exact_retries_do_not_rebind_a_revision_or_steal_a_pending_stamp() {
    let host = Clock::default();
    let mut store = Store::new();
    let mut worker = store.start(budget(1, 1, 1)).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    submit(&mut worker, &host, 2).unwrap();
    submit(&mut worker, &host, 2).unwrap();
    let (request, offer) = messages("completed", 2);
    let equivalent = request.replace("\"revision\":2", "\"revision\":20e-1");
    let conflict = Error::Runtime(rt::Error::Conflict);
    assert_eq!(
        worker
            .submit(
                &host,
                ticket(3),
                stamp(3),
                equivalent.as_bytes(),
                offer.as_bytes()
            )
            .unwrap_err(),
        conflict
    );
    assert_eq!(
        worker
            .submit(
                &host,
                ticket(2),
                stamp(2),
                request.as_bytes(),
                format!("{offer} ").as_bytes()
            )
            .unwrap_err(),
        conflict
    );
    assert_eq!(
        worker
            .send(&host, task(1), id(13), stamp(2), Command::Observe)
            .unwrap_err(),
        conflict
    );
    assert_eq!(worker.metrics(&host).queued, 1);
    assert_eq!(worker.runtime().events().len(), 1);
}

#[test]
fn oversized_or_ambiguous_operation_keys_never_enter_the_queue() {
    let mut store = Store::new();
    let host = Clock::default();
    let mut worker = store.start(budget(1, 0, 1)).unwrap();
    let (request, offer) = messages("completed", 2);
    for invalid in [
        r#"{"operation":["urn:uuid:00000000-0000-4000-8000-000000000001",2]}"#.to_owned(),
        request.replace("\"revision\":2", "\"revision\":2.00000000000000001"),
        request.replace("\"revision\":2", "\"revision\":2,\"revision\":2"),
        request.replace("\"revision\":2", "\"revision\":2e9999999"),
        request.replace("\"revision\":2", "\"revision\":0"),
        format!("{request}{}", " ".repeat(65_536)),
    ] {
        assert_eq!(
            worker
                .submit(
                    &host,
                    ticket(2),
                    stamp(2),
                    invalid.as_bytes(),
                    offer.as_bytes()
                )
                .unwrap_err(),
            Error::Runtime(rt::Error::Malformed)
        );
    }
    assert_eq!(worker.jobs().count(), 0);
}

#[test]
fn a_denied_dispatch_does_not_hold_capacity_despite_a_larger_budget() {
    let mut host = Clock::default();
    let mut denied = authority();
    denied.policy.project = Some(Scope::EMPTY);
    host.change = Some((task(1), Some(denied)));
    let mut store = Store::new();
    let mut worker = store.start(budget(1, 0, 3)).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    let (request, offer) = messages("omitted", 2);
    worker
        .submit(
            &host,
            ticket(2),
            stamp(2),
            request.as_bytes(),
            offer.as_bytes(),
        )
        .unwrap();
    submit(&mut worker, &host, 3).unwrap();
    worker.update(&host, budget(2, 1, 0)).unwrap();
    assert_eq!(
        worker.runtime().status(task(1)).unwrap().phase,
        Phase::Denied
    );
    assert_eq!(
        worker.runtime().status(task(2)).unwrap().phase,
        Phase::Unsupported
    );
    assert_eq!(worker.job(task(3)).unwrap().start_order, Some(1));
    assert_eq!(worker.metrics(&host).reserved, 1);
}

#[test]
fn competing_jobs_can_only_claim_one_operation_once() {
    let host = Clock::default();
    let mut store = Store::new();
    let worker = Mutex::new(store.start(budget(1, 2, 2)).unwrap());
    let (request, offer) = messages("completed", 1);
    let barrier = Barrier::new(2);
    let race = |n| {
        barrier.wait();
        worker
            .lock()
            .unwrap()
            .submit(
                &host,
                ticket(n),
                stamp(n),
                request.as_bytes(),
                offer.as_bytes(),
            )
            .map(|_| ())
    };
    let results =
        thread::scope(|s| [s.spawn(|| race(1)), s.spawn(|| race(2))].map(|h| h.join().unwrap()));
    assert!(results.contains(&Ok(())));
    assert!(results.contains(&Err(Error::Runtime(rt::Error::Conflict))));
    assert_eq!(worker.into_inner().unwrap().runtime().adapter().starts, 1);
}

#[test]
fn racing_cancel_confirmation_resize_and_failed_launch_drain_once() {
    let mut store = Store::new();
    let host = Clock::default();
    let mut worker = store.start(budget(1, 1, 4)).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    let (request, _) = messages("completed", 2);
    worker
        .submit(&host, ticket(2), stamp(2), request.as_bytes(), b"{}")
        .unwrap();
    for n in 3..=5 {
        submit(&mut worker, &host, n).unwrap();
    }
    send(&mut worker, &host, 1, 1, Command::Cancel).unwrap();
    let worker = Mutex::new(worker);
    let barrier = Barrier::new(4);
    thread::scope(|s| {
        for i in 0..4 {
            let worker = &worker;
            let barrier = &barrier;
            let host = &host;
            s.spawn(move || {
                barrier.wait();
                let mut worker = worker.lock().unwrap();
                match i {
                    0 | 1 => assert_eq!(
                        send(&mut worker, host, 1, 2, Command::ConfirmCancellation),
                        Ok(Phase::Cancelled)
                    ),
                    2 => worker.update(host, budget(2, 2, 4)).unwrap(),
                    _ => submit(&mut worker, host, 3).unwrap(),
                }
            });
        }
    });
    let worker = worker.into_inner().unwrap();
    assert_eq!(
        worker.job(task(2)).unwrap().state,
        State::FailedToStart(rt::Error::Malformed)
    );
    assert_eq!(worker.job(task(3)).unwrap().start_order, Some(2));
    assert_eq!(worker.job(task(4)).unwrap().start_order, Some(3));
    assert_eq!(worker.job(task(5)).unwrap().state, State::Queued);
    assert_eq!(worker.runtime().adapter().starts, 3);
    assert_eq!(worker.runtime().adapter().cancellation_requests, 1);
    assert_eq!(worker.metrics(&host).reserved, 2);
}

#[test]
fn full_task_history_keeps_the_oldest_replay_key() {
    let mut store = Store::new();
    let host = Clock::default();
    let mut worker = store.start(budget(1, 0, rt::MAX_TASKS)).unwrap();
    for n in 1..=u32::try_from(rt::MAX_TASKS).unwrap() {
        submit(&mut worker, &host, n).unwrap();
        worker.withdraw(&host, task(n), id(13)).unwrap();
    }
    assert_eq!(
        submit(&mut worker, &host, 999),
        Err(Error::Runtime(rt::Error::Capacity))
    );
    submit(&mut worker, &host, 1).unwrap();
    assert_eq!(worker.job(task(1)).unwrap().state, State::Withdrawn);
    assert_eq!(worker.metrics(&host).queued, 0);
}

// Each burst exceeds the release rate. A separate FIFO models the starts
// independently of scheduler metrics, including the drain after arrivals stop.
#[test]
fn bounded_soak() {
    for seed in [17_u32, 83] {
        let mut random = seed;
        let mut host = Clock::default();
        let mut store = Store::new();
        let mut worker = store.start(budget(1, 3, 8)).unwrap();
        let mut accepted = std::collections::VecDeque::new();
        let mut arrivals = 0;
        let mut released = 0;
        let mut overflow = 0;
        let mut longest = Duration::ZERO;
        let mut peak = 0;
        for tick in 0..200 {
            host.millis = tick;
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            for _ in 0..2 + random % 6 {
                arrivals += 1;
                if accepted.len() == 11 {
                    assert_eq!(submit(&mut worker, &host, arrivals), Err(Error::Overflow));
                    overflow += 1;
                } else {
                    submit(&mut worker, &host, arrivals).unwrap();
                    accepted.push_back(arrivals);
                }
            }
            let metrics = worker.metrics(&host);
            peak = peak.max(metrics.queued);
            assert_eq!(metrics.queued, accepted.len().saturating_sub(3));
            assert_eq!(metrics.reserved, accepted.len().min(3));
            let next = accepted.pop_front().unwrap();
            released += 1;
            send(&mut worker, &host, next, released, Command::Fail).unwrap();
        }
        for next in accepted {
            host.millis += 1;
            released += 1;
            send(&mut worker, &host, next, released, Command::Fail).unwrap();
        }
        for (index, job) in worker.jobs().enumerate() {
            assert_eq!(job.start_order, Some(index + 1));
            longest = longest.max(job.local_wait.unwrap());
            assert!(!job.reserved);
        }
        assert_eq!(peak, 8);
        assert!(longest <= Duration::from_millis(8));
        assert_eq!(arrivals, overflow + released);
        assert_eq!(
            worker.runtime().adapter().starts,
            usize::try_from(released).unwrap()
        );
        assert_eq!(worker.metrics(&host).queued, 0);
        eprintln!(
            "seed={seed} arrivals={arrivals} released={released} overflow={overflow} peak={peak} longest={longest:?}"
        );
    }
}

#[test]
fn history_backpressure_keeps_replay_recovery_and_completion_available() {
    let host = Clock::default();
    let mut store = Store::new();
    let mut worker = store.start(budget(1, 1, 1)).unwrap();
    submit(&mut worker, &host, 1).unwrap();
    submit(&mut worker, &host, 2).unwrap();
    send(&mut worker, &host, 1, 1, Command::Disconnect).unwrap();
    let mut next = 2;
    loop {
        match send(&mut worker, &host, 1, next, Command::Recheck) {
            Err(Error::Runtime(rt::Error::Capacity)) => break,
            result => result.unwrap(),
        };
        next += 1;
    }
    let before = worker.runtime().events().len();
    send(&mut worker, &host, 1, 2, Command::Recheck).unwrap();
    assert_eq!(worker.runtime().events().len(), before);
    send(&mut worker, &host, 1, next + 1, Command::Recover).unwrap();
    send(&mut worker, &host, 1, next + 2, Command::Cancel).unwrap();
    send(
        &mut worker,
        &host,
        1,
        next + 3,
        Command::ConfirmCancellation,
    )
    .unwrap();
    send(&mut worker, &host, 2, next + 4, Command::Observe).unwrap();
    assert_eq!(
        send(
            &mut worker,
            &host,
            2,
            next + 5,
            Command::Evidence(reference(4))
        ),
        Err(Error::Runtime(rt::Error::Capacity))
    );
    assert_eq!(
        send(
            &mut worker,
            &host,
            2,
            next + 6,
            Command::Evidence(reference(3))
        ),
        Ok(Phase::Completed)
    );
    assert_eq!(worker.metrics(&host).reserved, 0);
}

#[test]
fn stale_tickets_do_not_claim_the_replay_key() {
    let host = Clock::default();
    let mut store = Store::new();
    let mut worker = store.start(budget(1, 1, 0)).unwrap();
    let (request, offer) = messages("completed", 1);
    for (stale, expected) in [
        (
            Ticket {
                owner: id(99),
                ..ticket(1)
            },
            Error::StaleOwner,
        ),
        (
            Ticket {
                policy_revision: 6,
                ..ticket(1)
            },
            Error::StalePolicy,
        ),
    ] {
        assert_eq!(
            worker
                .submit(&host, stale, stamp(1), request.as_bytes(), offer.as_bytes())
                .unwrap_err(),
            expected
        );
    }
    submit(&mut worker, &host, 1).unwrap();
    assert_eq!(worker.runtime().adapter().starts, 1);
}

#[test]
fn holding_a_view_does_not_change_fifo_delivery() {
    let run = |held: bool| {
        let host = Clock::default();
        let mut store = Store::new();
        let mut worker = store.start(budget(1, 1, 2)).unwrap();
        let mut view = worker.metrics(&host);
        for n in 1..=3 {
            submit(&mut worker, &host, n).unwrap();
            if !held {
                view = worker.metrics(&host);
            }
        }
        for n in 1..=3 {
            send(&mut worker, &host, n, n, Command::Fail).unwrap();
        }
        assert_eq!(view.queued, if held { 0 } else { 2 });
        worker
            .runtime()
            .events()
            .iter()
            .filter(|e| e.command == Command::Dispatch)
            .map(|e| e.task)
            .collect::<Vec<_>>()
    };
    assert_eq!(run(true), run(false));
}
