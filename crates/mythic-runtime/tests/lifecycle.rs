// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

use mythic_audit::{
    AuditError, Checkpoint, History, Id, Integrity, Observation, ObservedAt, Outcome, Reason,
    Reference,
};
use mythic_enforcement::{self as sec, Adoption, Effect, Policy, Scope};
use mythic_runtime::{
    Binding, Command, Error, Phase, Rejection, RetentionError, Runtime, Stamp, Status, TaskId,
};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    os::unix::fs::PermissionsExt,
    sync::{Barrier, Mutex},
    thread,
};
use tempfile::TempDir;

const TRACES: &str = include_str!("../../../fixtures/mythic-execution/v0/traces.json");
const POLICY: Policy = Policy {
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

fn binding() -> Binding {
    Binding {
        task: TaskId(id(10)),
        actor: id(11),
        intent: reference(12),
        contract: reference(13),
    }
}

fn stamp(n: u32) -> Stamp {
    Stamp {
        command_id: id(1000 + n),
        observed_at: ObservedAt::try_from("2026-12-13T00:00:00Z").unwrap(),
    }
}

fn messages() -> (Vec<u8>, Vec<u8>) {
    let traces: Value = serde_json::from_str(TRACES).unwrap();
    let valid = &traces["completed"];
    (
        valid["request"].to_string().into_bytes(),
        valid["offer"].to_string().into_bytes(),
    )
}

struct Store {
    _temp: TempDir,
    history: History,
    head: Checkpoint,
}

impl Store {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let (history, head) = History::create(&File::open(temp.path()).unwrap(), id(20)).unwrap();
        Self {
            _temp: temp,
            history,
            head,
        }
    }

    fn runtime(&mut self) -> Runtime<'_, impl FnMut(Checkpoint) -> Result<(), RetentionError>> {
        Runtime::new(&mut self.history, self.head, |next| {
            self.head = next;
            Ok(())
        })
        .unwrap()
    }

    fn running(&mut self) -> Runtime<'_, impl FnMut(Checkpoint) -> Result<(), RetentionError>> {
        let mut rt = self.runtime();
        let (request, offer) = messages();
        rt.dispatch(binding(), stamp(0), &request, &offer, &POLICY)
            .unwrap();
        rt
    }
}

fn send(
    rt: &mut Runtime<'_, impl FnMut(Checkpoint) -> Result<(), RetentionError>>,
    n: u32,
    command: Command,
) -> Result<Status, Error> {
    rt.send(binding().task, stamp(n), command, &POLICY)
}

fn replay(case: &Value) -> Value {
    let mut store = Store::new();
    let mut rt = store.runtime();
    let id = binding().task;
    let mut current = POLICY;
    let result = rt.dispatch(
        binding(),
        stamp(0),
        case["request"].to_string().as_bytes(),
        case["offer"].to_string().as_bytes(),
        &current,
    );
    if let Err(error) = result {
        assert!(rt.events().is_empty());
        assert_eq!(rt.adapter().starts, 0);
        let reason = match error {
            Error::Malformed => "malformed",
            Error::UnsupportedVersion => "unsupported-version",
            other => panic!("{other}"),
        };
        return json!({"reason":reason, "detail":null, "effects":rt.adapter().observations});
    }
    let mut ids = (1..).map(stamp);
    for step in case["steps"].as_array().unwrap() {
        let command = match step.as_str() {
            Some("effect") => Command::Observe,
            Some("disconnect") => Command::Disconnect,
            Some("recover") => Command::Recover,
            Some("cancel") => {
                rt.send(id, ids.next().unwrap(), Command::Cancel, &current)
                    .unwrap();
                Command::ConfirmCancellation
            }
            Some("revoke") => {
                current.adoption = Adoption::Revoked;
                current.revision += 1;
                Command::Recheck
            }
            None => Command::Evidence(serde::Deserialize::deserialize(&step["evidence"]).unwrap()),
            other => panic!("unexpected fixture step {other:?}"),
        };
        match rt.send(id, ids.next().unwrap(), command, &current) {
            Ok(_) | Err(Error::Rejected(Rejection::WrongEvidence | Rejection::Terminal)) => (),
            other => panic!("{other:?}"),
        }
    }
    let reason = match rt.status(id).unwrap().phase {
        Phase::Active { .. } => "unknown",
        Phase::Completed => "completed",
        Phase::Revoked => "revoked",
        Phase::Cancelled => "cancelled",
        Phase::Denied => "denied",
        Phase::Unsupported => "unsupported",
        other => panic!("{other:?}"),
    };
    assert_eq!(
        rt.adapter().starts,
        usize::from(!matches!(reason, "denied" | "unsupported"))
    );
    json!({"reason":reason,"detail":rt.events()[0].missing,"effects":rt.adapter().observations})
}

#[test]
fn every_v0_trace_matches_reason_detail_and_effect_count() {
    let traces: Value = serde_json::from_str(TRACES).unwrap();
    let cases = traces.as_object().unwrap();
    assert_eq!(cases.len(), 13);
    for (name, case) in cases {
        assert_eq!(replay(case), case["expected"], "{name}");
    }
}

#[test]
fn ordered_commands_match_independently_anchored_records() {
    let mut store = Store::new();
    let mut rt = store.running();
    let commands = [
        Command::Dispatch,
        Command::Observe,
        Command::Disconnect,
        Command::Recover,
        Command::Observe,
        Command::Evidence(reference(3)),
    ];
    for (n, command) in (1..).zip(&commands[1..]) {
        send(&mut rt, n, *command).unwrap();
    }
    assert_eq!(rt.adapter().observations, 1);
    assert_eq!(
        rt.status(binding().task).unwrap().outcome(),
        Outcome::Success
    );
    assert_eq!(rt.events().len(), commands.len());
    for ((n, event), command) in (0..).zip(rt.events()).zip(commands) {
        assert_eq!(event.sequence, n + 1);
        assert_eq!(event.command, command);
        assert_eq!(event.task, binding().task);
        assert_eq!(event.entry.record.id, stamp(n).command_id);
        assert_eq!(event.entry.actor, binding().actor);
        assert_eq!(event.entry.intent, binding().intent);
        assert_eq!(event.entry.contract, binding().contract);
        assert_eq!(event.entry.execution_version, 0);
        assert_eq!(event.entry.operation, reference(1));
        assert_eq!(event.entry.requested_authority, reference(2));
        assert_eq!(event.entry.required_evidence, reference(3));
        assert_eq!(event.entry.policy_version, 0);
        assert_eq!(event.policy_revision, POLICY.revision);
    }
    let records =
        serde_json::to_value(rt.events().iter().map(|e| &e.entry).collect::<Vec<_>>()).unwrap();
    drop(rt);
    let page = store
        .history
        .export(store.head, 0..store.head.count())
        .unwrap();
    assert_eq!(page.verification.integrity, Integrity::Verified);
    assert_eq!(records, json!(page.entries()));
}

#[test]
fn two_jobs_racing_for_one_revision_start_once() {
    let mut store = Store::new();
    let runtime = Mutex::new(store.runtime());
    let barrier = Barrier::new(2);
    let (request, offer) = messages();
    let dispatch = |n| {
        let job = Binding {
            task: TaskId(id(30 + n)),
            ..binding()
        };
        barrier.wait();
        runtime
            .lock()
            .unwrap()
            .dispatch(job, stamp(n), &request, &offer, &POLICY)
    };
    let results = thread::scope(|scope| {
        [scope.spawn(|| dispatch(1)), scope.spawn(|| dispatch(2))]
            .map(|handle| handle.join().unwrap())
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(results.contains(&Err(Error::Conflict)));
    assert_eq!(runtime.into_inner().unwrap().adapter().starts, 1);
}

#[test]
fn tightening_policy_while_queued_anchors_denial_before_observation() {
    let mut store = Store::new();
    let mut rt = store.running();
    let policy = Mutex::new(POLICY);
    let barrier = Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            barrier.wait();
            let status = rt
                .send(
                    binding().task,
                    stamp(1),
                    Command::Observe,
                    &policy.lock().unwrap(),
                )
                .unwrap();
            assert_eq!(status.phase, Phase::Denied);
        });
        *policy.lock().unwrap() = Policy {
            revision: 8,
            project: Some(Scope::EMPTY),
            ..POLICY
        };
        barrier.wait();
    });
    assert_eq!(rt.adapter().observations, 0);
    assert_eq!(rt.events()[1].policy_revision, 8);
    drop(rt);
    let page = store.history.export(store.head, 1..2).unwrap();
    assert_eq!(page.entries()[0].decision.reason, Reason::OutsideProject);
    assert_eq!(page.entries()[0].policy_version, 0);
}

#[test]
fn restored_permissions_do_not_revive_a_stale_owner() {
    let mut store = Store::new();
    let mut rt = store.running();
    let current = Policy {
        revision: 9,
        ..POLICY
    };
    assert_eq!(
        rt.send(binding().task, stamp(1), Command::Observe, &current),
        Err(Error::Rejected(Rejection::StalePolicy))
    );
    assert_eq!(rt.status(binding().task).unwrap().phase, Phase::Interrupted);
    assert_eq!(
        send(&mut rt, 2, Command::Observe),
        Err(Error::Rejected(Rejection::Terminal))
    );
    assert_eq!(rt.adapter().observations, 0);
}

#[test]
fn dispatch_and_cancel_retries_preserve_the_pending_fence_across_recovery() {
    let mut store = Store::new();
    let mut rt = store.running();
    let (request, offer) = messages();
    for n in [0, 1] {
        rt.dispatch(binding(), stamp(n), &request, &offer, &POLICY)
            .unwrap();
    }
    for n in [2, 2, 3] {
        send(&mut rt, n, Command::Cancel).unwrap();
    }
    assert_eq!(rt.events().len(), 4);
    assert_eq!(rt.adapter().starts, 1);
    assert_eq!(rt.adapter().cancellation_requests, 1);
    let pending = send(&mut rt, 4, Command::Disconnect).unwrap();
    assert_eq!(pending.outcome(), Outcome::Unknown);
    assert_eq!(
        send(&mut rt, 5, Command::ConfirmCancellation),
        Err(Error::Rejected(Rejection::Disconnected))
    );
    send(&mut rt, 6, Command::Recover).unwrap();
    assert_eq!(
        send(&mut rt, 7, Command::Observe),
        Err(Error::Rejected(Rejection::CancellationPending))
    );
    assert_eq!(
        send(&mut rt, 8, Command::ConfirmCancellation)
            .unwrap()
            .outcome(),
        Outcome::Cancelled
    );
    assert_eq!(rt.adapter().observations, 0);
}

#[test]
fn an_early_success_cannot_be_replayed_after_observation() {
    let mut store = Store::new();
    let mut rt = store.running();
    let early = Command::Evidence(reference(3));
    let error = Err(Error::Rejected(Rejection::MissingObservation));
    assert_eq!(send(&mut rt, 1, early), error);
    send(&mut rt, 2, Command::Observe).unwrap();
    assert_eq!(send(&mut rt, 1, early), error);
    assert_eq!(send(&mut rt, 2, Command::Fail), Err(Error::Conflict));
    assert_eq!(
        rt.events()[1].rejection,
        Some(Rejection::MissingObservation)
    );
    assert_eq!(
        rt.status(binding().task).unwrap().outcome(),
        Outcome::Unknown
    );
}

#[test]
fn disconnected_claim_and_wrong_revision_cannot_complete_a_task() {
    let mut store = Store::new();
    let mut rt = store.running();
    send(&mut rt, 1, Command::Observe).unwrap();
    send(&mut rt, 2, Command::Disconnect).unwrap();
    assert_eq!(
        send(&mut rt, 3, Command::Evidence(reference(3))),
        Err(Error::Rejected(Rejection::Disconnected))
    );
    send(&mut rt, 4, Command::Recover).unwrap();
    let stale = Reference {
        revision: 2,
        ..reference(3)
    };
    assert_eq!(
        send(&mut rt, 5, Command::Evidence(stale)),
        Err(Error::Rejected(Rejection::WrongEvidence))
    );
    assert_eq!(
        rt.status(binding().task).unwrap().outcome(),
        Outcome::Unknown
    );
}

#[test]
fn late_success_is_retained_as_a_claim_without_overwriting_failure() {
    let mut store = Store::new();
    let mut rt = store.running();
    send(&mut rt, 1, Command::Observe).unwrap();
    send(&mut rt, 2, Command::Fail).unwrap();
    assert_eq!(
        send(&mut rt, 3, Command::Evidence(reference(3))),
        Err(Error::Rejected(Rejection::Terminal))
    );
    let late = &rt.events()[3];
    assert_eq!(
        late.entry.observation,
        Observation::ProviderClaim(Outcome::Success)
    );
    assert_eq!(late.rejection, Some(Rejection::Terminal));
    assert_eq!(late.status.outcome(), Outcome::Failure);
}

#[test]
fn checkpoint_loss_stops_delivery_and_leaves_an_unverified_suffix() {
    for fail_at in 1..=3 {
        let mut store = Store::new();
        let mut rt = Runtime::new(&mut store.history, store.head, |head| {
            if head.count() == fail_at {
                return Err(RetentionError);
            }
            store.head = head;
            Ok(())
        })
        .unwrap();
        let (request, offer) = messages();
        let result = rt
            .dispatch(binding(), stamp(0), &request, &offer, &POLICY)
            .and_then(|_| send(&mut rt, 1, Command::Observe))
            .and_then(|_| send(&mut rt, 2, Command::Evidence(reference(3))));
        assert_eq!(result, Err(Error::Retention));
        assert_eq!(rt.adapter().starts, usize::from(fail_at > 1));
        assert_eq!(rt.adapter().observations, usize::from(fail_at > 2));
        assert_eq!(rt.events().len(), (fail_at - 1) as usize);
        if fail_at > 1 {
            assert_eq!(rt.status(binding().task).unwrap().phase, Phase::Interrupted);
        }
        assert_eq!(
            rt.dispatch(binding(), stamp(3), &request, &offer, &POLICY),
            Err(Error::Stopped)
        );
        drop(rt);
        let report = store.history.verify(Some(store.head)).unwrap();
        assert_eq!(report.covered, fail_at - 1);
        assert_eq!(report.integrity, Integrity::VerifiedPrefix);
        assert_eq!(
            store.history.recover(store.head),
            Err(AuditError::Unverified)
        );
    }
}

#[test]
fn invalid_audit_link_stops_the_adapter_before_start() {
    let mut store = Store::new();
    let mut rt = store.runtime();
    let (request, offer) = messages();
    let invalid = Stamp {
        command_id: reference(3).id,
        ..stamp(0)
    };
    assert_eq!(
        rt.dispatch(binding(), invalid, &request, &offer, &POLICY),
        Err(Error::Audit(AuditError::InvalidEntry))
    );
    assert_eq!(
        rt.dispatch(binding(), stamp(1), &request, &offer, &POLICY),
        Err(Error::Stopped)
    );
    assert_eq!(rt.adapter().starts, 0);
}

#[test]
fn a_new_worker_cannot_start_over_an_existing_history() {
    let mut store = Store::new();
    drop(store.running());
    assert!(matches!(
        Runtime::new(&mut store.history, store.head, |_| Ok(())),
        Err(Error::Conflict)
    ));
}

#[test]
fn edits_to_bound_inputs_conflict_but_a_distinct_revision_can_run() {
    let mut store = Store::new();
    let mut rt = store.running();
    let (request, offer) = messages();
    let mut changed: Value = serde_json::from_slice(&request).unwrap();
    changed["instruction"] = json!("This is a different instruction");
    assert_eq!(
        rt.dispatch(
            binding(),
            stamp(1),
            changed.to_string().as_bytes(),
            &offer,
            &POLICY
        ),
        Err(Error::Conflict)
    );
    let other = Binding {
        task: TaskId(id(44)),
        ..binding()
    };
    changed["operation"]["revision"] = json!(2);
    rt.dispatch(
        other,
        stamp(2),
        changed.to_string().as_bytes(),
        &offer,
        &POLICY,
    )
    .unwrap();
    rt.send(other.task, stamp(3), Command::Observe, &POLICY)
        .unwrap();
    assert!(!rt.status(binding().task).unwrap().observed);
    assert_eq!(rt.adapter().starts, 2);
}

#[test]
fn first_missing_capability_is_reported_in_request_order() {
    let mut store = Store::new();
    let mut rt = store.runtime();
    let (request, offer) = messages();
    let mut changed: Value = serde_json::from_slice(&request).unwrap();
    changed["required"] = json!(["offline", "second", "first"]);
    let status = rt
        .dispatch(
            binding(),
            stamp(0),
            changed.to_string().as_bytes(),
            &offer,
            &POLICY,
        )
        .unwrap();
    assert_eq!(status.phase, Phase::Unsupported);
    assert_eq!(rt.events()[0].missing.as_deref(), Some("second"));
    assert_eq!(rt.adapter().starts, 0);
}

#[test]
fn malformed_envelopes_never_establish_an_exchange_or_echo_input() {
    let mut store = Store::new();
    let mut rt = store.runtime();
    let (request, offer) = messages();
    let request = String::from_utf8(request).unwrap();
    let offer = String::from_utf8(offer).unwrap();
    for bad in [
        request.replace("\"revision\":1", "\"revision\":1.00000000000000001"),
        request.replace("\"revision\":1", "\"revision\":0"),
        request.replace("\"revision\":1", "\"revision\":2147483648"),
        request.replace("\"version\":0", "\"version\":1,\"version\":0"),
        request.replace("\"revision\":1", "\"revision\":2,\"revision\":1"),
        request.replace("Choose a traversal order", ""),
        request.replace("Inspect the supplied graph", &"😃".repeat(1025)),
        request.replacen('{', "{\"compensates\":null,", 1),
        request.replace("urn:uuid:", "URN:UUID:"),
        request.replace("\"offline\"", "\"offline\",\"offline\""),
        "[".repeat(65_537),
    ] {
        assert_eq!(
            rt.dispatch(
                binding(),
                stamp(0),
                bad.as_bytes(),
                offer.as_bytes(),
                &POLICY
            ),
            Err(Error::Malformed)
        );
    }
    for bad in [
        offer.replace("offline", "PRIVATE-MARKER"),
        offer.replace("\"version\":0", "\"version\":0,\"version\":0"),
        offer.replace("offline", &"x".repeat(33)),
        offer.replace("\"offline\"", "\"offline\",\"offline\""),
        r#"[0,["offline"],"observe"]"#.to_owned(),
    ] {
        assert_eq!(
            rt.dispatch(
                binding(),
                stamp(0),
                request.as_bytes(),
                bad.as_bytes(),
                &POLICY
            ),
            Err(Error::Malformed)
        );
    }
    assert_eq!(
        rt.dispatch(
            binding(),
            stamp(0),
            request.as_bytes(),
            offer.replace("\"version\":0", "\"version\":1").as_bytes(),
            &POLICY
        ),
        Err(Error::UnsupportedVersion)
    );
    assert_eq!(rt.adapter().starts, 0);
    assert!(rt.events().is_empty());
    let valid = request
        .replace("\"revision\":1", "\"revision\":100e-2")
        .replace("Inspect the supplied graph", "PRIVATE-MARKER");
    rt.dispatch(
        binding(),
        stamp(0),
        valid.as_bytes(),
        offer.as_bytes(),
        &POLICY,
    )
    .unwrap();
    assert!(!format!("{:?}", rt.events()).contains("PRIVATE-MARKER"));
}

#[test]
fn full_task_table_keeps_the_first_replay_key_and_allows_cancellation() {
    let mut store = Store::new();
    let mut rt = store.running();
    let (request, offer) = messages();
    let mut changed: Value = serde_json::from_slice(&request).unwrap();
    let limit = u32::try_from(mythic_runtime::MAX_TASKS).unwrap();
    for revision in 2..=limit + 1 {
        changed["operation"]["revision"] = json!(revision);
        let job = Binding {
            task: TaskId(id(10_000 + revision)),
            ..binding()
        };
        let result = rt.dispatch(
            job,
            stamp(revision),
            changed.to_string().as_bytes(),
            &offer,
            &POLICY,
        );
        if revision > limit {
            assert_eq!(result, Err(Error::Capacity));
        } else {
            result.unwrap();
        }
    }
    rt.dispatch(binding(), stamp(0), &request, &offer, &POLICY)
        .unwrap();
    assert_eq!(rt.adapter().starts, mythic_runtime::MAX_TASKS);
    assert!(
        send(&mut rt, 1, Command::Cancel)
            .unwrap()
            .cancellation_pending()
    );
}
