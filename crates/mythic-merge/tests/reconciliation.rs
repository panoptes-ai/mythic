// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use mythic_merge::{Approval, Choice, Plan, Reason, Revision, Side};
use mythic_store::{Error, Snapshot, Store, content_id};
use rustix::process::{Pid, Signal, kill_process_group};
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tempfile::{TempDir, tempdir};

const BASE: &[u8] = include_bytes!("../fixtures/base.json");
const LEFT: &[u8] = include_bytes!("../fixtures/left.json");
const RIGHT: &[u8] = include_bytes!("../fixtures/right.json");
const DECISION: &str = "urn:uuid:00000000-0000-4000-8000-000000000001";
const SECOND: Revision = Revision {
    id: DECISION,
    number: 2,
};

fn choice(inputs: &[Snapshot; 3], side: Side) -> Choice<'static> {
    Choice {
        reviewed: inputs.each_ref().map(Snapshot::id),
        side,
        actor: "urn:uuid:00000000-0000-4000-8000-000000000010",
        basis: "Use the checkout rules verified in the inventory trial.",
        observed_at: "2026-12-17T12:00:00Z",
        review_id: "urn:uuid:00000000-0000-4000-8000-000000000020",
        decision_id: "urn:uuid:00000000-0000-4000-8000-000000000021",
    }
}

fn batch(bytes: &[u8]) -> Vec<Value> {
    serde_json::from_slice(bytes).unwrap()
}

fn append(store: &Store, bytes: &[u8]) {
    store
        .publish(store.read().unwrap().id(), bytes, |_| true)
        .unwrap();
}

fn add(store: &Store, records: &[Value]) {
    append(store, &serde_json::to_vec(records).unwrap());
}

fn decision(n: u32) -> Value {
    let mut record = batch(LEFT).remove(0);
    record["id"] = json!(format!("urn:uuid:00000000-0000-4000-8000-{n:012}"));
    record
}

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
    inputs: [Store; 3],
    target: Store,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let create = |name: &str| {
            let dir = root.join(name);
            fs::create_dir(&dir).unwrap();
            let store = Store::create(&dir).unwrap();
            append(&store, BASE);
            store
        };
        let inputs = ["base", "left", "right"].map(create);
        let target = create("result");
        Self {
            _temp: temp,
            root,
            inputs,
            target,
        }
    }

    fn divergent() -> Self {
        let f = Self::new();
        append(&f.inputs[1], LEFT);
        append(&f.inputs[2], RIGHT);
        f
    }

    fn snapshots(&self) -> [Snapshot; 3] {
        self.inputs.each_ref().map(|store| store.read().unwrap())
    }

    fn stage(&self) -> PathBuf {
        self.root.join("result/.mythic/.pending")
    }
}

fn plan([base, left, right]: &[Snapshot; 3]) -> Plan<'_> {
    Plan::new(base, left, right).unwrap()
}

#[test]
fn divergent_values_require_a_choice_and_preserve_each_observation() {
    let f = Fixture::divergent();
    let inputs = f.snapshots();
    let p = plan(&inputs);
    assert!(matches!(p.clean(), Err(Error::Conflict)));
    assert!(p.conflicts()[&SECOND].contains(&Reason::Divergent));
    assert_eq!(
        p.alternatives(SECOND),
        [None, Some(&batch(LEFT)[0]), Some(&batch(RIGHT)[0])]
    );
}

#[test]
fn unrelated_additions_survive_but_links_to_a_losing_link_do_not() {
    let f = Fixture::divergent();
    let mut dependent = batch(RIGHT).remove(1);
    dependent["object"]["id"] = dependent["id"].take();
    dependent["id"] = decision(4)["id"].take();
    let mut partial = dependent.clone();
    partial["id"] = decision(7)["id"].take();
    dependent["object"]["revision"] = json!(1);
    let mut indirect = decision(5);
    indirect["superseded_by"] = json!({"id":dependent["id"],"revision":1});
    indirect["lifecycle"] = json!("superseded");
    add(
        &f.inputs[2],
        &[dependent, indirect, decision(6), partial.clone()],
    );
    let inputs = f.snapshots();
    let proposal = plan(&inputs).resolve(choice(&inputs, Side::Left)).unwrap();
    let additions: Vec<_> = proposal.additions().collect();
    assert_eq!(
        &additions[..3],
        &[&batch(LEFT)[0], &batch(LEFT)[1], &decision(6)]
    );
    assert_eq!(additions[3], &partial);
    assert_eq!(additions.len(), 6);
}

#[test]
fn larger_revision_cannot_win_a_fork() {
    let f = Fixture::new();
    append(&f.inputs[1], LEFT);
    let mut third = decision(1);
    third["revision"] = json!(3);
    add(&f.inputs[2], &[third]);
    let inputs = f.snapshots();
    let p = plan(&inputs);
    assert!(p.conflicts()[&SECOND].contains(&Reason::CompetingSuccessors));
    let proposal = p.resolve(choice(&inputs, Side::Left)).unwrap();
    assert_eq!(proposal.additions().next().unwrap()["revision"], 2);
}

#[test]
fn incompatible_kind_cannot_extend_base_even_when_chosen() {
    let f = Fixture::new();
    let mut changed = decision(1);
    changed["kind"] = json!("intent");
    fs::remove_file(f.root.join("left/.mythic/001.json")).unwrap();
    add(&f.inputs[1], &[changed]);
    let inputs = f.snapshots();
    let p = plan(&inputs);
    assert!(p.conflicts()[&SECOND].contains(&Reason::ChangedKind));
    assert!(matches!(
        p.resolve(choice(&inputs, Side::Left)),
        Err(Error::Conflict)
    ));
}

#[test]
fn distinct_relationships_can_compete_to_supersede_the_same_revision() {
    let f = Fixture::new();
    for (branch, bytes) in f.inputs[1..].iter().zip([LEFT, RIGHT]) {
        let mut link = batch(bytes).remove(1);
        link["predicate"] = json!("supersedes");
        link["object"]["revision"] = json!(1);
        add(branch, &[link]);
    }
    let inputs = f.snapshots();
    let p = plan(&inputs);
    assert_eq!(p.conflicts().len(), 2);
    assert!(
        p.conflicts()
            .values()
            .all(|reasons| reasons.contains(&Reason::CompetingSuccessors))
    );
    let proposal = p.resolve(choice(&inputs, Side::Right)).unwrap();
    assert_eq!(proposal.additions().next(), Some(&inputs[2].records()[1]));
    assert_eq!(proposal.additions().count(), 3);
}

#[test]
fn a_choice_cannot_be_reused_after_a_change_to_either_input() {
    for branch in [1, 2] {
        let f = Fixture::divergent();
        let inputs = f.snapshots();
        let old = choice(&inputs, Side::Left);
        add(&f.inputs[branch], &[decision(7)]);
        assert!(matches!(
            plan(&f.snapshots()).resolve(old),
            Err(Error::Stale)
        ));
    }
}

#[test]
fn change_during_final_review_removes_the_stage() {
    let f = Fixture::divergent();
    let inputs = f.snapshots();
    let proposal = plan(&inputs).resolve(choice(&inputs, Side::Left)).unwrap();
    let result = proposal.publish(f.inputs.each_ref(), &f.target, |_| {
        if f.stage().exists() {
            add(&f.inputs[2], &[decision(7)]);
        }
        Approval::AllowWithRetainedHistory(inputs.each_ref().map(Snapshot::id))
    });
    assert_eq!(result, Err(Error::Stale));
    assert_eq!(f.target.read().unwrap().id(), inputs[0].id());
    assert!(!f.stage().exists());
}

#[test]
fn authority_and_retention_are_required_on_both_checks() {
    let f = Fixture::divergent();
    let inputs = f.snapshots();
    let proposal = plan(&inputs).resolve(choice(&inputs, Side::Left)).unwrap();
    for after_staging in [false, true] {
        for authority_only in [false, true] {
            let outcome = proposal.publish(f.inputs.each_ref(), &f.target, |_| {
                if after_staging && !f.stage().exists() {
                    Approval::AllowWithRetainedHistory(inputs.each_ref().map(Snapshot::id))
                } else if authority_only {
                    Approval::Allow
                } else {
                    Approval::Deny
                }
            });
            assert_eq!(outcome, Err(Error::Denied));
            assert_eq!(f.target.read().unwrap().id(), inputs[0].id());
            assert!(!f.stage().exists());
        }
    }
}

#[test]
fn abandoned_stage_cannot_be_adopted_or_overwritten() {
    let f = Fixture::divergent();
    let inputs = f.snapshots();
    let proposal = plan(&inputs).resolve(choice(&inputs, Side::Right)).unwrap();
    fs::write(f.stage(), b"[{").unwrap();
    let publish = || {
        proposal.publish(f.inputs.each_ref(), &f.target, |_| {
            Approval::AllowWithRetainedHistory(inputs.each_ref().map(Snapshot::id))
        })
    };
    assert_eq!(publish(), Err(Error::Pending));
    assert_eq!(fs::read(f.stage()).unwrap(), b"[{");
    assert_eq!(f.target.read().unwrap().id(), inputs[0].id());
    fs::rename(f.stage(), f.root.join("quarantine")).unwrap();
    assert_eq!(publish().unwrap(), f.target.read().unwrap().id());
    assert_eq!(
        inputs.each_ref().map(Snapshot::id),
        f.snapshots().each_ref().map(Snapshot::id)
    );
}

#[test]
fn insufficient_space_for_provenance_blocks_the_entire_resolution() {
    let f = Fixture::divergent();
    add(&f.inputs[1], &(100..352).map(decision).collect::<Vec<_>>());
    let inputs = f.snapshots();
    assert!(matches!(
        plan(&inputs).resolve(choice(&inputs, Side::Left)),
        Err(Error::Limit)
    ));
    assert_eq!(f.target.read().unwrap().id(), inputs[0].id());
}

#[test]
fn review_must_not_capture_a_dangling_reference() {
    let f = Fixture::divergent();
    let inputs = f.snapshots();
    let mut c = choice(&inputs, Side::Left);
    c.review_id = "urn:uuid:00000000-0000-4000-8000-000000000012";
    assert!(matches!(plan(&inputs).resolve(c), Err(Error::Conflict)));
}

#[test]
fn a_different_retained_history_cannot_authorize_the_result() {
    let f = Fixture::divergent();
    let inputs = f.snapshots();
    let proposal = plan(&inputs).resolve(choice(&inputs, Side::Left)).unwrap();
    let mut retained = inputs.each_ref().map(Snapshot::id);
    retained.swap(1, 2);
    assert_eq!(
        proposal.publish(f.inputs.each_ref(), &f.target, |_| {
            Approval::AllowWithRetainedHistory(retained)
        }),
        Err(Error::Denied)
    );
    assert_eq!(f.target.read().unwrap().id(), inputs[0].id());
}

#[test]
fn immutable_base_rewrite_and_its_links_stay_in_the_original_history() {
    let f = Fixture::new();
    let mut rewritten = batch(LEFT);
    rewritten[0]["revision"] = json!(1);
    rewritten[1]["object"]["revision"] = json!(1);
    fs::write(
        f.root.join("right/.mythic/001.json"),
        serde_json::to_vec(&rewritten).unwrap(),
    )
    .unwrap();
    let inputs = f.snapshots();
    let p = plan(&inputs);
    assert!(matches!(
        p.resolve(choice(&inputs, Side::Right)),
        Err(Error::Conflict)
    ));
    let safe = p.resolve(choice(&inputs, Side::Left)).unwrap();
    assert_eq!(safe.additions().count(), 2);
    assert_eq!(f.inputs[2].read().unwrap().records(), rewritten);
}

#[test]
fn an_unreviewed_destination_cannot_receive_a_partial_merge() {
    let f = Fixture::new();
    add(&f.inputs[1], &[decision(7)]);
    add(&f.target, &[decision(8)]);
    let before = f.target.read().unwrap().id();
    let inputs = f.snapshots();
    let proposal = plan(&inputs).clean().unwrap();
    assert_eq!(
        proposal.publish(f.inputs.each_ref(), &f.target, |_| panic!("unreviewed")),
        Err(Error::Stale)
    );
    assert_eq!(f.target.read().unwrap().id(), before);
}

#[test]
fn malformed_provenance_fails_validation_before_staging() {
    let f = Fixture::divergent();
    let inputs = f.snapshots();
    let mut c = choice(&inputs, Side::Left);
    c.actor = "urn:uuid:00000000-0000-4000-8000-00000000000z";
    let proposal = plan(&inputs).resolve(c).unwrap();
    assert_eq!(
        proposal.publish(f.inputs.each_ref(), &f.target, |_| panic!("invalid")),
        Err(Error::Rejected("invalid_record"))
    );
    assert_eq!(f.target.read().unwrap().id(), inputs[0].id());
}

// Only fixed commands and generated local repositories. No inherited config,
// hooks, interactive prompts, credentials, network protocols or captured output.
fn git(root: &Path, args: &[&str]) {
    let mut child = Command::new("/usr/bin/git")
        .current_dir(root)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_ALLOW_PROTOCOL", "file")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "gc.auto=0",
        ])
        .args(args)
        .process_group(0)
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
            let killed = kill_process_group(Pid::from_child(&child), Signal::KILL);
            child.wait().unwrap();
            panic!("git {args:?} timed out: {killed:?}");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn commit(root: &Path) {
    git(root, &["add", "-A", "--", ".mythic"]);
    git(root, &["commit", "-qm", "Fixture records"]);
}

fn branches() -> Fixture {
    let temp = tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let base_dir = root.join("base");
    git(&root, &["init", "-q", "-b", "base", "base"]);
    let base = Store::create(&base_dir).unwrap();
    append(&base, BASE);
    commit(&base_dir);
    let [left, right, target] = ["left", "right", "result"].map(|name| {
        git(
            &base_dir,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                name,
                &format!("../{name}"),
                "base",
            ],
        );
        Store::open(&root.join(name)).unwrap()
    });
    Fixture {
        _temp: temp,
        root,
        inputs: [base, left, right],
        target,
    }
}

#[test]
fn independent_batch_two_additions_merge_once_even_with_different_number_spellings() {
    let f = branches();
    add(&f.inputs[1], &[decision(4), decision(5)]);
    let right = serde_json::to_string(&[decision(5), decision(6)])
        .unwrap()
        .replace("\"revision\":2", "\"revision\":2.00e0");
    fs::write(f.root.join("right/.mythic/002.json"), right).unwrap();
    for branch in ["left", "right"] {
        commit(&f.root.join(branch));
    }
    let inputs = f.snapshots();
    let proposal = plan(&inputs).clean().unwrap();
    let result = proposal
        .publish(f.inputs.each_ref(), &f.target, |_| Approval::Allow)
        .unwrap();
    let merged = f.target.read().unwrap();
    assert_eq!(
        &merged.records()[1..],
        &[decision(4), decision(5), decision(6)]
    );
    assert_eq!(
        proposal.publish(f.inputs.each_ref(), &f.target, |_| panic!("duplicate")),
        Ok(result)
    );
    assert_eq!(merged.id(), f.target.read().unwrap().id());
}

#[test]
fn deletion_cannot_erase_an_accepted_constraint_or_a_concurrent_update() {
    let f = branches();
    fs::remove_file(f.root.join("left/.mythic/001.json")).unwrap();
    commit(&f.root.join("left"));
    let mut update = batch(LEFT);
    update[1]["object"]["revision"] = json!(1);
    add(&f.inputs[2], &update);
    commit(&f.root.join("right"));
    let inputs = f.snapshots();
    let p = plan(&inputs);
    assert!(
        p.conflicts()[&Revision {
            id: DECISION,
            number: 1
        }]
            .contains(&Reason::Missing(Side::Left))
    );
    assert!(matches!(p.clean(), Err(Error::Conflict)));
    p.resolve(choice(&inputs, Side::Right))
        .unwrap()
        .publish(f.inputs.each_ref(), &f.target, |_| {
            Approval::AllowWithRetainedHistory(inputs.each_ref().map(Snapshot::id))
        })
        .unwrap();
    let merged = f.target.read().unwrap();
    assert_eq!(merged.records()[0], batch(BASE)[0]);
    assert_eq!(&merged.records()[1..3], update);
}

#[test]
fn clean_clone_recovers_choice_and_both_original_endpoints_after_rebase() {
    let f = branches();
    append(&f.inputs[1], LEFT);
    append(&f.inputs[2], RIGHT);
    for branch in ["left", "right"] {
        commit(&f.root.join(branch));
    }
    let inputs = f.snapshots();
    let proposal = plan(&inputs).resolve(choice(&inputs, Side::Left)).unwrap();
    let id = proposal
        .publish(f.inputs.each_ref(), &f.target, |batch| {
            assert!(batch.iter().eq(proposal.additions()));
            Approval::AllowWithRetainedHistory(inputs.each_ref().map(Snapshot::id))
        })
        .unwrap();
    let result = f.root.join("result");
    commit(&result);
    // Rebase onto an independent change without moving the reviewed base.
    git(&result, &["switch", "-c", "unrelated", "base"]);
    fs::write(result.join("catalog.txt"), "in stock").unwrap();
    git(&result, &["add", "--", "catalog.txt"]);
    git(&result, &["commit", "-qm", "Unrelated change"]);
    git(&result, &["switch", "result"]);
    git(&result, &["rebase", "unrelated"]);
    git(
        &f.root,
        &[
            "clone",
            "--no-local",
            "--no-hardlinks",
            "-b",
            "result",
            "--",
            "base",
            "fresh",
        ],
    );
    let fresh = f.root.join("fresh");
    let target = Store::open(&fresh).unwrap();
    let clone = target.read().unwrap();
    assert_eq!(clone.id(), id);
    assert_eq!(&clone.records()[1..3], batch(LEFT));
    let review = &clone.records()[3];
    let adoption = &clone.records()[4];
    let mut selected = serde_json::to_vec(&clone.records()[1..3]).unwrap();
    selected.push(b'\n');
    assert_eq!(review["sources"][3]["content_id"], content_id(&selected));
    assert!(review["text"].as_str().unwrap().contains("Prefer Left"));
    assert!(
        review["text"]
            .as_str()
            .unwrap()
            .contains(&format!("{DECISION}@2"))
    );
    assert_eq!(
        adoption["adoption"]["actor"],
        choice(&inputs, Side::Left).actor
    );
    assert_eq!(adoption["text"], choice(&inputs, Side::Left).basis);
    assert_eq!(
        adoption["adoption"]["reference"],
        json!({"id":review["id"],"revision":1})
    );

    let retained = ["base", "left", "right"].map(|name| {
        let path = format!("../recovered-{name}");
        git(
            &fresh,
            &[
                "worktree",
                "add",
                "--detach",
                &path,
                &format!("origin/{name}"),
            ],
        );
        Store::open(&fresh.join(path).canonicalize().unwrap()).unwrap()
    });
    let recovered = retained.each_ref().map(|s| s.read().unwrap());
    for (index, snapshot) in recovered.iter().enumerate() {
        assert_eq!(
            review["sources"][index]["content_id"],
            content_id(&snapshot.export().unwrap())
        );
        assert_eq!(snapshot.id(), inputs[index].id());
    }
    assert_eq!(&recovered[1].records()[1..], batch(LEFT));
    assert_eq!(&recovered[2].records()[1..], batch(RIGHT));
    let retry = plan(&recovered)
        .resolve(choice(&recovered, Side::Left))
        .unwrap();
    assert_eq!(
        retry.publish(retained.each_ref(), &target, |_| panic!("duplicate")),
        Ok(id)
    );
    assert_eq!(
        clone.export().unwrap(),
        target.read().unwrap().export().unwrap()
    );
    git(&fresh, &["diff", "--exit-code", "HEAD"]);
}
