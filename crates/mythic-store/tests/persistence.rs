// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use mythic_store::{Error, Evidence, Store, content_id};
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Barrier,
    thread,
    time::{Duration, Instant},
};
use tempfile::{TempDir, tempdir};

const INPUT: &[u8] = include_bytes!("../fixtures/records.json");
const PARTIAL: &[u8] = include_bytes!("../../../tools/mythic-inspect/examples/partial.json");
const EVIDENCE: &str = "urn:uuid:00000000-0000-4000-8000-000000000004";

fn setup() -> (TempDir, PathBuf, Store) {
    let temp = tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let store = Store::create(&root).unwrap();
    (temp, root, store)
}

fn decision(revision: u32, text: &str) -> Vec<u8> {
    let mut records: Vec<Value> = serde_json::from_slice(INPUT).unwrap();
    records[0]["revision"] = json!(revision);
    records[0]["text"] = json!(text);
    serde_json::to_vec(&records[..1]).unwrap()
}

// Fixed local operations in a fresh fixture with no inherited Git configuration.
fn git(root: &Path, args: &[&str]) {
    let mut child = Command::new("/usr/bin/git")
        .current_dir(root)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_ALLOW_PROTOCOL", "file")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
        ])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "git {args:?} failed: {status}");
            return;
        }
        if start.elapsed() > Duration::from_secs(15) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("git {args:?} timed out");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn clean_clone_has_exact_source_and_records_without_local_state() {
    let (_temp, root, store) = setup();
    git(&root, &["init", "-q"]);
    fs::write(root.join("catalog.txt"), "stock > 0\n").unwrap();
    let expected = store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let data = root.join(".mythic");
    fs::create_dir(data.join("local")).unwrap();
    fs::write(data.join("local/cache"), "SYNTHETIC_PRIVATE").unwrap();
    fs::write(data.join(".pending"), "SYNTHETIC_PARTIAL").unwrap();
    git(&root, &["add", "--", "."]);
    git(&root, &["commit", "-qm", "source and records"]);
    git(
        &root,
        &["clone", "--local", "--no-hardlinks", "--", ".", "fresh"],
    );

    let clone = root.join("fresh");
    let snapshot = Store::open(&clone).unwrap().read().unwrap();
    assert_eq!(snapshot.id(), expected);
    assert_eq!(
        snapshot.records(),
        serde_json::from_slice::<Vec<Value>>(INPUT).unwrap()
    );
    let source = &snapshot.records()[1]["sources"][0];
    assert_eq!(
        source["content_id"],
        content_id(&fs::read(clone.join("catalog.txt")).unwrap())
    );
    assert_eq!(
        snapshot.export().unwrap(),
        fs::read(clone.join(".mythic/001.json")).unwrap()
    );
    assert_eq!(fs::read_dir(clone.join(".mythic")).unwrap().count(), 2);
}

#[test]
fn external_availability_is_separate_from_recorded_provenance() {
    let (_temp, _, store) = setup();
    store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let snapshot = store.read().unwrap();
    assert_eq!(
        snapshot.evidence(EVIDENCE, 1, Some(b"2 passed\n")),
        Evidence::DigestMatches
    );
    assert_eq!(snapshot.evidence(EVIDENCE, 1, None), Evidence::Unavailable);
    assert_eq!(
        snapshot.evidence(EVIDENCE, 1, Some(b"old")),
        Evidence::DigestMismatch
    );
    assert_eq!(
        snapshot.evidence(EVIDENCE, 2, None),
        Evidence::UnknownReference
    );
    assert_eq!(snapshot.records()[3]["availability"], "available");
}

#[test]
fn partial_export_preserves_missing_revision_instead_of_substituting_another() {
    let (_temp, _, store) = setup();
    store
        .publish(store.read().unwrap().id(), PARTIAL, |_| true)
        .unwrap();
    let bytes = store.read().unwrap().export().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        serde_json::from_slice::<Value>(PARTIAL).unwrap()
    );
}

#[test]
fn denied_text_and_opaque_references_never_reach_disk_or_errors() {
    let (_temp, root, store) = setup();
    let start = store.read().unwrap().id();
    let mut records: Vec<Value> = serde_json::from_slice(INPUT).unwrap();
    for pointer in ["/text", "/sources/0/reference"] {
        *records[1].pointer_mut(pointer).unwrap() = json!("SYNTHETIC_PRIVATE");
        let result = store.publish(start, &serde_json::to_vec(&records).unwrap(), |batch| {
            batch
                .iter()
                .all(|r| r.pointer(pointer) != Some(&json!("SYNTHETIC_PRIVATE")))
        });
        assert_eq!(result, Err(Error::Denied));
        assert_eq!(fs::read_dir(root.join(".mythic")).unwrap().count(), 1);
    }
}

#[test]
fn revocation_after_staging_preserves_history_and_discards_only_our_stage() {
    let (_temp, root, store) = setup();
    let prior = store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let stage = root.join(".mythic/.pending");
    let result = store.publish(prior, &decision(2, "revoked"), |_| !stage.exists());
    assert_eq!(result, Err(Error::Denied));
    assert_eq!(store.read().unwrap().id(), prior);
    assert!(!stage.exists());
}

#[test]
fn read_only_store_retains_the_previous_bytes() {
    let (_temp, root, store) = setup();
    let prior = store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let path = root.join(".mythic");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o500)).unwrap();
    let result = store.publish(prior, &decision(2, "denied"), |_| true);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(result.is_err());
    assert_eq!(store.read().unwrap().id(), prior);
}

#[test]
fn interrupted_stage_cannot_be_adopted_or_overwritten_on_retry() {
    let (_temp, root, store) = setup();
    let prior = store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let partial = root.join(".mythic/.pending");
    fs::write(&partial, b"[{").unwrap();
    let reopened = Store::open(&root).unwrap();
    assert_eq!(reopened.read().unwrap().id(), prior);
    let next = decision(2, "recovered");
    assert_eq!(
        reopened.publish(prior, &next, |_| true),
        Err(Error::Pending)
    );
    assert_eq!(fs::read(&partial).unwrap(), b"[{");
    // Operator quarantines the abandoned stage after stopping all writers.
    fs::rename(partial, root.join("quarantine")).unwrap();
    let after = reopened.publish(prior, &next, |_| true).unwrap();
    assert_eq!(reopened.read().unwrap().id(), after);
}

#[test]
fn lost_acknowledgement_and_equivalent_numbers_cannot_duplicate_history() {
    let (_temp, root, store) = setup();
    let start = store.read().unwrap().id();
    store.publish(start, INPUT, |_| true).unwrap();
    let reopened = Store::open(&root).unwrap();
    assert_eq!(reopened.publish(start, INPUT, |_| true), Err(Error::Stale));
    let current = reopened.read().unwrap().id();
    let replay = std::str::from_utf8(INPUT)
        .unwrap()
        .replace("\"revision\": 1", "\"revision\": 1.00e0");
    assert_eq!(
        reopened.publish(current, replay.as_bytes(), |_| panic!("unexpected write")),
        Ok(current)
    );
    assert!(!root.join(".mythic/002.json").exists());
}

#[test]
fn conflicting_revisions_and_kind_changes_reject_the_whole_append() {
    let (_temp, _, store) = setup();
    let prior = store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let conflict = decision(1, "other");
    let changed = String::from_utf8(decision(2, "other"))
        .unwrap()
        .replace("decision", "intent");
    for invalid in [conflict, changed.into_bytes()] {
        assert_eq!(
            store.publish(prior, &invalid, |_| true),
            Err(Error::Conflict)
        );
        assert_eq!(store.read().unwrap().id(), prior);
    }
}

#[test]
fn simultaneous_publications_cannot_overwrite_a_winner() {
    let (_temp, root, store) = setup();
    let start = store.read().unwrap().id();
    let barrier = Barrier::new(2);
    let results = thread::scope(|scope| {
        let writers = ["first", "second"].map(|text| {
            let peer = Store::open(&root).unwrap();
            let ready = &barrier;
            scope.spawn(move || {
                let mut initial = true;
                peer.publish(start, &decision(1, text), |_| {
                    if initial {
                        initial = false;
                        ready.wait();
                    }
                    true
                })
            })
        });
        writers.map(|writer| writer.join().unwrap())
    });
    let winner = store.read().unwrap();
    assert_eq!(winner.records().len(), 1);
    assert_eq!(results.iter().filter(|r| **r == Ok(winner.id())).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, Err(Error::Pending | Error::Stale)))
            .count(),
        1
    );
}

#[test]
fn publication_rechecks_the_expected_history_after_review() {
    let (_temp, _, store) = setup();
    let start = store.read().unwrap().id();
    let mut winner = None;
    let result = store.publish(start, INPUT, |_| {
        if winner.is_none() {
            winner = Some(
                store
                    .publish(start, &decision(1, "other writer"), |_| true)
                    .unwrap(),
            );
        }
        true
    });
    assert_eq!(result, Err(Error::Stale));
    assert_eq!(Some(store.read().unwrap().id()), winner);
}

#[test]
fn unsafe_and_malformed_input_cannot_start_a_write() {
    let (_temp, _, store) = setup();
    let start = store.read().unwrap().id();
    let invalid = [
        (
            br#"[{"schema_version":1}]"#.to_vec(),
            Error::UnsupportedVersion,
        ),
        (
            br#"[{"nested":{"id":1,"\u0069d":1}}]"#.to_vec(),
            Error::Rejected("duplicate_key"),
        ),
        (
            br#"[{"revision":1.000000000000000001}]"#.to_vec(),
            Error::Rejected("invalid_number"),
        ),
        (
            br#"[{"schema_version":0}]"#.to_vec(),
            Error::Rejected("invalid_record"),
        ),
        (
            format!("{}{}", "[".repeat(13), "]".repeat(13)).into_bytes(),
            Error::Rejected("too_deep"),
        ),
        (
            serde_json::to_vec(&[0; 257][..]).unwrap(),
            Error::Rejected("too_many_items"),
        ),
        (vec![b' '; 1_048_577], Error::Limit),
    ];
    for (input, expected) in invalid {
        assert_eq!(
            store.publish(start, &input, |_| panic!("unexpected review")),
            Err(expected)
        );
    }
    assert_eq!(store.read().unwrap().id(), start);
}

#[test]
fn ambiguous_layout_or_modified_ignore_rules_prevent_publication() {
    let (_temp, root, store) = setup();
    let start = store.read().unwrap().id();
    let data = root.join(".mythic");
    fs::write(data.join("002.json"), INPUT).unwrap();
    assert!(store.read().is_err());
    fs::rename(data.join("002.json"), data.join("unknown")).unwrap();
    assert!(matches!(store.read(), Err(Error::UnsafeLayout)));
    fs::remove_file(data.join("unknown")).unwrap();
    fs::write(data.join(".gitignore"), b"").unwrap();
    assert_eq!(
        store.publish(start, INPUT, |_| true),
        Err(Error::UnsafeLayout)
    );
    assert!(Store::create(&root).is_err());
}

#[test]
fn traversal_and_links_cannot_select_inputs() {
    let (_temp, root, store) = setup();
    let outside = root.join("unrelated");
    fs::write(&outside, INPUT).unwrap();
    let file = root.join(".mythic/001.json");
    symlink(&outside, &file).unwrap();
    assert!(store.read().is_err());
    fs::remove_file(&file).unwrap();
    fs::hard_link(&outside, &file).unwrap();
    assert!(store.read().is_err());
    let alias = root.join("alias");
    symlink(&root, &alias).unwrap();
    assert!(Store::open(&alias).is_err());
    assert!(Store::open(&root.join(".mythic/..")).is_err());
    assert_eq!(fs::read(outside).unwrap(), INPUT);
}

#[test]
fn replacing_the_stage_does_not_publish_or_delete_the_substitute() {
    let (_temp, root, store) = setup();
    let start = store.read().unwrap().id();
    let path = root.join(".mythic/.pending");
    let unrelated = root.join("unrelated");
    fs::write(&unrelated, "untouched").unwrap();
    let result = store.publish(start, INPUT, |_| {
        if path.exists() {
            fs::remove_file(&path).unwrap();
            symlink(&unrelated, &path).unwrap();
        }
        true
    });
    assert!(result.is_err());
    assert!(path.is_symlink());
    assert_eq!(fs::read_to_string(unrelated).unwrap(), "untouched");
    assert_eq!(store.read().unwrap().id(), start);
}

#[test]
fn swapping_the_directory_during_review_cannot_redirect_a_write() {
    let (_temp, root, store) = setup();
    let start = store.read().unwrap().id();
    let data = root.join(".mythic");
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    let result = store.publish(start, INPUT, |_| {
        fs::rename(&data, root.join("previous")).unwrap();
        symlink(&other, &data).unwrap();
        true
    });
    assert_eq!(result, Err(Error::Stale));
    assert_eq!(fs::read_dir(other).unwrap().count(), 0);
}

#[test]
fn a_new_revision_retains_prior_records_and_old_relationship_targets() {
    let (_temp, root, store) = setup();
    let first = store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let original = fs::read(root.join(".mythic/001.json")).unwrap();
    let id = store
        .publish(first, &decision(2, "updated"), |_| true)
        .unwrap();
    let snapshot = Store::open(&root).unwrap().read().unwrap();
    assert_eq!(snapshot.id(), id);
    assert_ne!(id, first);
    assert_eq!(snapshot.records()[0]["revision"], 1);
    assert_eq!(snapshot.records()[2]["object"]["revision"], 1);
    assert_eq!(snapshot.records()[5]["revision"], 2);
    assert_eq!(fs::read(root.join(".mythic/001.json")).unwrap(), original);
}

#[test]
fn complete_history_respects_the_inspector_array_bound() {
    let (_temp, _, store) = setup();
    let revisions: Vec<Value> = (1..=256)
        .map(|n| {
            let mut batch: Vec<Value> = serde_json::from_slice(&decision(n, "v")).unwrap();
            batch.pop().unwrap()
        })
        .collect();
    let input = serde_json::to_vec(&revisions).unwrap();
    let full = store
        .publish(store.read().unwrap().id(), &input, |_| true)
        .unwrap();
    assert_eq!(
        store.publish(full, &decision(257, "overflow"), |_| true),
        Err(Error::Limit)
    );
    assert_eq!(store.read().unwrap().records(), revisions);
}

#[test]
fn external_edits_during_approval_fence_the_write_even_with_the_same_batch_count() {
    let (_temp, root, store) = setup();
    let first = store
        .publish(store.read().unwrap().id(), INPUT, |_| true)
        .unwrap();
    let path = root.join(".mythic/001.json");
    let external = decision(1, "external edit");
    let result = store.publish(first, &decision(2, "next"), |_| {
        fs::write(&path, &external).unwrap();
        true
    });
    assert_eq!(result, Err(Error::Stale));
    assert_eq!(fs::read(path).unwrap(), external);
    assert!(!root.join(".mythic/002.json").exists());
}
