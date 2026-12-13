// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

use mythic_audit::{
    AuditError, Checkpoint, Class, Decision, DecisionResult, Entry, History, Id, Integrity,
    Observation, ObservedAt, Outcome, Permission, Reason, Reference, Scope,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::fs::{PermissionsExt, symlink},
    sync::Barrier,
    thread,
};
use tempfile::TempDir;

const CASES: &str = include_str!("../../../fixtures/mythic-authority/v0/cases.json");
const TRACES: &str = include_str!("../../../fixtures/mythic-execution/v0/traces.json");
const CANARY: &str = "PRIVATE-COMMAND-AND-PATH-789";

fn id(number: u32) -> Id {
    Id::try_from(format!("urn:uuid:00000000-0000-4000-8000-{number:012x}").as_str()).unwrap()
}

fn reference(number: u32) -> Reference {
    Reference {
        id: id(number),
        revision: 1,
    }
}

fn entry(number: u32, observation: Observation) -> Entry {
    Entry {
        record: reference(100 + number),
        observed_at: ObservedAt::try_from("2026-12-13T00:00:00Z").unwrap(),
        actor: id(5),
        intent: reference(6),
        contract: Reference {
            id: id(7),
            revision: 2,
        },
        execution_version: 0,
        policy_version: 0,
        operation: reference(1),
        requested_authority: reference(2),
        required_evidence: reference(3),
        decision: Decision {
            resolved_revision: Some(1),
            scope: Scope::try_from([Permission::ReadGraph].as_slice()).unwrap(),
            class: Class::Simulated,
            reason: Reason::Satisfied,
        },
        observation,
    }
}

fn store() -> (TempDir, File, History, Checkpoint) {
    let temp = tempfile::tempdir().unwrap();
    fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let dir = File::open(temp.path()).unwrap();
    let (history, empty) = History::create(&dir, id(9)).unwrap();
    (temp, dir, history, empty)
}

#[test]
fn decisions_round_trip_the_accepted_exchanges_without_raw_inputs() {
    let (temp, _, mut history, mut head) = store();
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let mut traces: Value = serde_json::from_str(TRACES).unwrap();
    traces["completed"]["request"]["instruction"] = json!(CANARY);
    let mut writer = history.writer(head).unwrap();
    let mut originals = Vec::new();
    for case in cases["cases"].as_object().unwrap().values() {
        let trace = case["input"]["trace"].as_str().unwrap_or("completed");
        let request = &traces[trace]["request"];
        for expected in [&case["expected"], &case["expected_at_effect"]] {
            if expected.is_null() {
                continue;
            }
            let mut event = entry(head.count(), Observation::DecisionOnly);
            event.operation = Deserialize::deserialize(&request["operation"]).unwrap();
            event.requested_authority = Deserialize::deserialize(&request["authority"]).unwrap();
            event.required_evidence = Deserialize::deserialize(&request["evidence"]).unwrap();
            event.decision = Decision {
                resolved_revision: Deserialize::deserialize(&expected["revision"]).unwrap(),
                scope: Deserialize::deserialize(&expected["scope"]).unwrap(),
                class: Deserialize::deserialize(&expected["class"]).unwrap(),
                reason: Deserialize::deserialize(&expected["reason"]).unwrap(),
            };
            assert_eq!(json!(event.decision.result()), expected["result"]);
            head = writer.append(&event).unwrap();
            originals.push(event);
        }
    }
    assert_eq!(head.count(), 24);
    let page = history.export(head, 0..head.count()).unwrap();
    assert_eq!(page.entries(), originals);
    let error = ObservedAt::try_from(CANARY).unwrap_err();
    assert_eq!(error, AuditError::InvalidEntry);
    for bytes in [
        fs::read(temp.path().join("history")).unwrap(),
        serde_json::to_vec(&page).unwrap(),
        page.portable_json().unwrap(),
        format!("{error} {error:?}").into_bytes(),
    ] {
        assert!(
            !bytes
                .windows(CANARY.len())
                .any(|window| window == CANARY.as_bytes())
        );
    }
}

#[test]
fn unresolved_and_denied_keep_different_authority_evidence() {
    let (_temp, _, mut history, empty) = store();
    let mut denied = entry(1, Observation::DecisionOnly);
    denied.decision.scope.clear();
    denied.decision.reason = Reason::OutsideGrant;
    let mut unresolved = entry(2, Observation::DecisionOnly);
    unresolved.requested_authority = reference(4);
    unresolved.decision.scope.clear();
    unresolved.decision.reason = Reason::UnresolvedAuthority;
    unresolved.decision.resolved_revision = None;
    let mut writer = history.writer(empty).unwrap();
    let _first = writer.append(&denied).unwrap();
    let head = writer.append(&unresolved).unwrap();
    let page = history.export(head, 0..2).unwrap();
    assert_eq!(page.entries()[0].decision.result(), DecisionResult::Denied);
    assert_eq!(page.entries(), [denied, unresolved]);
}

#[test]
fn racing_writers_cannot_both_advance_one_checkpoint() {
    let (_temp, dir, history, empty) = store();
    drop(history);
    let barrier = Barrier::new(2);
    let (first, second) = thread::scope(|scope| {
        let race = |number| {
            barrier.wait();
            History::open(&dir)?
                .writer(empty)?
                .append(&entry(number, Observation::DecisionOnly))
        };
        let other = scope.spawn(move || race(1));
        (race(2), other.join().unwrap())
    });
    let (head, winner, loser) = match (first, second) {
        (Ok(head), Err(error)) => (head, 2, error),
        (Err(error), Ok(head)) => (head, 1, error),
        results => panic!("expected one writer: {results:?}"),
    };
    assert!(matches!(loser, AuditError::Busy | AuditError::Unverified));
    let mut history = History::open(&dir).unwrap();
    assert!(matches!(history.writer(empty), Err(AuditError::Unverified)));
    let latest = history
        .writer(head)
        .unwrap()
        .append(&entry(3, Observation::DecisionOnly))
        .unwrap();
    assert_eq!(
        history.export(latest, 0..2).unwrap().entries(),
        [
            entry(winner, Observation::DecisionOnly),
            entry(3, Observation::DecisionOnly)
        ]
    );
}

#[test]
fn only_the_anchored_prefix_can_be_exported() {
    let (_temp, dir, mut history, empty) = store();
    let mut writer = history.writer(empty).unwrap();
    let first = writer
        .append(&entry(1, Observation::ProviderClaim(Outcome::Success)))
        .unwrap();
    let latest = writer
        .append(&entry(2, Observation::LocalProcess(Outcome::Failure)))
        .unwrap();
    drop(history);

    let mut reopened = History::open(&dir).unwrap();
    let missing = reopened.verify(None).unwrap();
    assert_eq!(missing.integrity, Integrity::MissingCheckpoint);
    assert_eq!((missing.checkpoint, missing.covered), (None, 0));
    let page = reopened.export(first, 0..1).unwrap();
    assert_eq!(page.verification.integrity, Integrity::VerifiedPrefix);
    assert_eq!(page.verification.covered, 1);
    assert_eq!(page.verification.checkpoint, Some(first));
    assert_eq!(reopened.export(first, 0..2).unwrap_err(), AuditError::Limit);
    assert_eq!(reopened.recover(first), Err(AuditError::Unverified));
    assert_eq!(
        reopened.verify(Some(latest)).unwrap().integrity,
        Integrity::Verified
    );
}

#[test]
fn altered_reordered_deleted_and_truncated_histories_lose_coverage() {
    let (temp, dir, mut history, empty) = store();
    let path = temp.path().join("history");
    let header = fs::read(&path).unwrap();
    let mut writer = history.writer(empty).unwrap();
    let _first = writer
        .append(&entry(1, Observation::ProviderClaim(Outcome::Failure)))
        .unwrap();
    let first = fs::read(&path).unwrap();
    let head = writer
        .append(&entry(2, Observation::LocalProcess(Outcome::Success)))
        .unwrap();
    drop(history);
    let original = fs::read(&path).unwrap();
    let first_frame = &first[header.len()..];
    let last_frame = &original[first.len()..];
    let modified = std::str::from_utf8(first_frame)
        .unwrap()
        .replace("failure", "success")
        .into_bytes();
    for (copy, expected) in [
        (
            [&header[..], &modified, last_frame].concat(),
            Integrity::Mismatch,
        ),
        (
            [&header[..], last_frame, first_frame].concat(),
            Integrity::Mismatch,
        ),
        (
            [&header[..], last_frame, last_frame].concat(),
            Integrity::Mismatch,
        ),
        ([&header[..], last_frame].concat(), Integrity::Truncated),
        (first, Integrity::Truncated),
        (
            original[..original.len() - 1].to_vec(),
            Integrity::Truncated,
        ),
        (Vec::new(), Integrity::Truncated),
    ] {
        fs::write(&path, &copy).unwrap();
        let mut altered = History::open(&dir).unwrap();
        let report = altered.verify(Some(head)).unwrap();
        assert_eq!(report.integrity, expected);
        assert_eq!((report.checkpoint, report.covered), (Some(head), 0));
        assert_eq!(
            altered.verify(None).unwrap().integrity,
            Integrity::MissingCheckpoint
        );
        assert!(altered.export(head, 0..1).is_err());
        assert!(matches!(altered.writer(head), Err(AuditError::Unverified)));
        assert_eq!(altered.recover(head), Err(AuditError::Unverified));
        assert_eq!(fs::read(&path).unwrap(), copy);
    }
}

#[test]
fn interrupted_append_never_promotes_success() {
    let (temp, dir, mut history, empty) = store();
    let path = temp.path().join("history");
    let mut writer = history.writer(empty).unwrap();
    let before = writer
        .append(&entry(1, Observation::LocalProcess(Outcome::Unknown)))
        .unwrap();
    let prefix = fs::read(&path).unwrap();
    let after = writer
        .append(&entry(2, Observation::IndependentCheck(Outcome::Success)))
        .unwrap();
    drop(history);
    let complete = fs::read(&path).unwrap();
    let frame = &complete[prefix.len()..];

    // Simulate observable bytes before a write, during it (including all JSON
    // but missing padding), after write and after sync without checkpoint retention.
    for (written, synced) in [
        (0, false),
        (1, false),
        (frame.len() / 2, false),
        (frame.len() - 1, false),
        (frame.len(), false),
        (frame.len(), true),
    ] {
        fs::write(&path, &prefix).unwrap();
        let mut file = OpenOptions::new().append(true).open(&path).unwrap();
        file.write_all(&frame[..written]).unwrap();
        if synced {
            file.sync_all().unwrap();
        }
        drop(file);
        let mut reopened = History::open(&dir).unwrap();
        let page = reopened.export(before, 0..1).unwrap();
        assert_eq!(
            page.entries()[0].observation,
            Observation::LocalProcess(Outcome::Unknown)
        );
        assert_eq!(page.verification.covered, 1);
        if written > 0 {
            assert_eq!(page.verification.integrity, Integrity::VerifiedPrefix);
            assert!(matches!(
                reopened.writer(before),
                Err(AuditError::Unverified)
            ));
        }
        if written == frame.len() {
            assert_eq!(reopened.recover(before), Err(AuditError::Unverified));
            assert_eq!(fs::read(&path).unwrap(), complete);
        } else {
            assert_eq!(
                reopened.verify(Some(after)).unwrap().integrity,
                Integrity::Truncated
            );
            assert_eq!(reopened.recover(before).unwrap(), written as u64);
            drop(reopened);
            assert_eq!(fs::read(&path).unwrap(), prefix);
            let mut recovered = History::open(&dir).unwrap();
            let next = recovered
                .writer(before)
                .unwrap()
                .append(&entry(3, Observation::LocalProcess(Outcome::Failure)))
                .unwrap();
            assert_eq!(
                recovered.export(next, 1..2).unwrap().entries()[0].observation,
                Observation::LocalProcess(Outcome::Failure)
            );
        }
    }
    // A separately retained checkpoint can cover the complete synced write.
    let retained = serde_json::to_vec(&after).unwrap();
    let trusted = serde_json::from_slice(&retained).unwrap();
    let mut history = History::open(&dir).unwrap();
    assert_eq!(
        history.verify(Some(trusted)).unwrap().integrity,
        Integrity::Verified
    );
}

#[test]
fn a_different_store_cannot_reuse_the_anchor() {
    let (_temp, _dir, _history, empty) = store();
    let other = tempfile::tempdir().unwrap();
    fs::set_permissions(other.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let (mut history, _) = History::create(&File::open(other.path()).unwrap(), id(10)).unwrap();
    assert_eq!(
        history.verify(Some(empty)).unwrap().integrity,
        Integrity::Mismatch
    );
}

#[test]
fn no_recreation_or_link_following() {
    let (temp, dir, history, _) = store();
    assert!(History::create(&dir, id(20)).is_err());
    drop(history);
    let path = temp.path().join("history");
    let outside = temp.path().join(CANARY);
    fs::rename(&path, &outside).unwrap();
    let original = fs::read(&outside).unwrap();
    assert!(History::open(&dir).is_err());
    symlink(&outside, &path).unwrap();
    assert!(History::open(&dir).is_err());
    fs::remove_file(&path).unwrap();
    fs::hard_link(&outside, &path).unwrap();
    assert!(matches!(History::open(&dir), Err(AuditError::UnsafeStore)));
    assert_eq!(fs::read(&outside).unwrap(), original);
}

#[test]
fn invalid_revisions_and_inconsistent_decisions_never_reach_disk() {
    let (temp, _dir, mut history, empty) = store();
    let path = temp.path().join("history");
    let original = fs::read(&path).unwrap();
    let mut writer = history.writer(empty).unwrap();
    let mut event = entry(1, Observation::DecisionOnly);
    event.operation.revision = 0;
    assert_eq!(writer.append(&event), Err(AuditError::InvalidEntry));
    event.operation.revision = u32::MAX;
    assert_eq!(writer.append(&event), Err(AuditError::InvalidEntry));
    event.operation.revision = 1;
    event.decision.reason = Reason::OutsideGrant;
    assert_eq!(writer.append(&event), Err(AuditError::InvalidEntry));
    event.decision.scope.clear();
    event.decision.resolved_revision = Some(2);
    assert_eq!(writer.append(&event), Err(AuditError::InvalidEntry));
    event.decision.reason = Reason::Revoked;
    assert_eq!(writer.append(&event), Err(AuditError::InvalidEntry));
    assert_eq!(fs::read(path).unwrap(), original);
}

#[test]
fn maximum_valid_entry_fits_and_pages_are_bounded() {
    let (_temp, _dir, mut history, empty) = store();
    let mut event = entry(1, Observation::IndependentCheck(Outcome::Cancelled));
    for r in [
        &mut event.record,
        &mut event.intent,
        &mut event.contract,
        &mut event.operation,
        &mut event.requested_authority,
        &mut event.required_evidence,
    ] {
        r.revision = 2_147_483_647;
    }
    event.decision.resolved_revision = Some(event.requested_authority.revision);
    event.decision.class = Class::Enforced;
    event.decision.scope = Scope::from([
        Permission::ReadGraph,
        Permission::ReplaceGraph,
        Permission::RunAnalyzer,
        Permission::SendGraph,
        Permission::UseSigner,
        Permission::PublishReport,
    ]);
    let mut writer = history.writer(empty).unwrap();
    let mut head = empty;
    for index in 0..257 {
        event.record.id = id(100 + index);
        head = writer.append(&event).unwrap();
    }
    assert_eq!(history.export(head, 0..257).unwrap_err(), AuditError::Limit);
    let page = history.export(head, 1..257).unwrap();
    assert_eq!(page.entries().len(), 256);
    assert_eq!(page.entries().last(), Some(&event));
    assert!(page.portable_json().unwrap().len() < 1 << 20);
}

#[test]
fn provider_success_remains_a_claim_alongside_observed_failures() {
    let (_temp, _, mut history, empty) = store();
    let events = [
        entry(1, Observation::ProviderClaim(Outcome::Success)),
        entry(2, Observation::LocalProcess(Outcome::Failure)),
        entry(3, Observation::IndependentCheck(Outcome::Failure)),
    ];
    let mut writer = history.writer(empty).unwrap();
    let mut head = empty;
    for event in &events {
        head = writer.append(event).unwrap();
    }
    let page = history.export(head, 0..3).unwrap();
    assert_eq!(page.entries(), events);
    let audit = serde_json::to_vec(&page).unwrap();
    let mut document: Value = serde_json::from_reader(audit.as_slice()).unwrap();
    let decoded: Vec<Entry> = serde_json::from_value(document["entries"].take()).unwrap();
    assert_eq!(decoded, events);
    let actual: Value = serde_json::from_slice(&page.portable_json().unwrap()).unwrap();
    let expected: Value = serde_json::from_str(include_str!("partial.json")).unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn exact_replay_is_preserved_but_conflicting_revisions_cannot_be_published() {
    let claim = entry(1, Observation::ProviderClaim(Outcome::Success));
    let changed = entry(1, Observation::LocalProcess(Outcome::Success));
    for (first, second) in [(&claim, &changed), (&changed, &claim)] {
        let (_temp, _, mut history, empty) = store();
        let mut writer = history.writer(empty).unwrap();
        let _original = writer.append(first).unwrap();
        let replay = writer.append(first).unwrap();
        let conflict = writer.append(second).unwrap();
        let page = history.export(replay, 0..2).unwrap();
        let array: Vec<Value> = serde_json::from_slice(&page.portable_json().unwrap()).unwrap();
        assert_eq!(array.len(), 2);
        assert_eq!(array[0], array[1]);
        let page = history.export(conflict, 0..3).unwrap();
        assert_eq!(page.entries().len(), 3);
        assert_eq!(page.portable_json(), Err(AuditError::RevisionConflict));
    }
}

#[test]
fn replaced_file_cannot_redirect_an_open_writer() {
    let (temp, dir, mut history, empty) = store();
    let path = temp.path().join("history");
    let other = temp.path().join("unrelated");
    fs::write(&other, CANARY).unwrap();
    let mut writer = history.writer(empty).unwrap();
    fs::remove_file(&path).unwrap();
    symlink(&other, &path).unwrap();
    assert_eq!(
        writer.append(&entry(1, Observation::DecisionOnly)),
        Err(AuditError::UnsafeStore)
    );
    assert_eq!(fs::read_to_string(other).unwrap(), CANARY);
    assert!(History::open(&dir).is_err());
}

#[test]
fn malformed_frame_diagnostics_omit_input_and_block_export() {
    let (temp, _, mut history, empty) = store();
    let path = temp.path().join("history");
    let header_len = fs::metadata(&path).unwrap().len() as usize;
    let head = history
        .writer(empty)
        .unwrap()
        .append(&entry(1, Observation::DecisionOnly))
        .unwrap();
    let mut bytes = fs::read(&path).unwrap();
    let field = format!(r#"{{"{CANARY}":true}}"#);
    bytes[header_len..header_len + field.len()].copy_from_slice(field.as_bytes());
    fs::write(path, bytes).unwrap();
    let error = history.export(head, 0..1).unwrap_err();
    assert!(!format!("{error} {error:?}").contains(CANARY));
    assert_eq!(
        history.verify(Some(head)).unwrap().integrity,
        Integrity::Mismatch
    );
}

#[test]
fn invalid_id_and_timestamp_cannot_enter_a_record() {
    for text in [
        CANARY,
        "urn:uuid:00000000-0000-1000-8000-000000000001",
        "urn:uuid:00000000-0000-4000-0000-000000000001",
        "urn:uuid:00000000-0000-4000-8000-00000000000A",
    ] {
        assert_eq!(Id::try_from(text), Err(AuditError::InvalidEntry));
    }
    assert_eq!(
        ObservedAt::try_from("2026-12-13T00:00:0XZ"),
        Err(AuditError::InvalidEntry)
    );
}
