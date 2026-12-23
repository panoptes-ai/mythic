// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

use mythic_audit::{Id, Reference};
use mythic_runtime::{Binding, TaskId};
use mythic_store::Store;
use mythic_workspace::{Blob, Effect, Error, Files, Job, Project};
use std::{
    fs,
    os::unix::{fs::symlink, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Barrier, Mutex},
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

const DECISION: &[u8] = include_bytes!("../fixtures/decision.json");

fn job(n: u32) -> Job {
    let id = |i: u32| {
        Id::try_from(format!("urn:uuid:00000000-0000-4000-8000-{i:012}").as_str()).unwrap()
    };
    let reference = |i| Reference {
        id: id(i),
        revision: 1,
    };
    Job {
        binding: Binding {
            task: TaskId(id(n)),
            actor: id(20),
            intent: reference(21),
            contract: reference(22),
        },
        operation: reference(n + 100),
    }
}
fn sources() -> Files {
    Files::from([(
        "src/stock".into(),
        Blob {
            bytes: Arc::from(&b"base"[..]),
            executable: false,
        },
    )])
}
fn project() -> (TempDir, Project) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap().join("project");
    (temp, Project::create(&root, sources()).unwrap())
}
fn allocate(p: &mut Project, n: u32) -> PathBuf {
    let base = p.target().unwrap().clone();
    p.allocate(job(n), &base, |_| true).unwrap()
}
fn append(root: &Path, bytes: &[u8]) {
    let store = Store::open(root).unwrap();
    store
        .publish(store.read().unwrap().id(), bytes, |_| true)
        .unwrap();
}

// Fixed commands on synthetic local repositories. No user Git configuration.
fn git(root: &Path, args: &[&str]) -> String {
    let mut child = Command::new("/usr/bin/git")
        .current_dir(root)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_ALLOW_PROTOCOL", "file")
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(15) {
            use rustix::process::{Pid, Signal, kill_process_group};
            let killed = kill_process_group(Pid::from_child(&child), Signal::KILL);
            child.wait().unwrap();
            panic!("test git timeout {killed:?}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

#[test]
fn simultaneous_writers_have_independent_files_and_no_git_control() {
    let (_temp, mut p) = project();
    let paths = [allocate(&mut p, 1), allocate(&mut p, 2)];
    let ready = Barrier::new(2);
    thread::scope(|scope| {
        for (i, path) in paths.iter().enumerate() {
            let ready = &ready;
            scope.spawn(move || {
                assert!(!path.join(".git").exists());
                fs::write(path.join("src/stock"), [i as u8]).unwrap();
                ready.wait();
                assert_eq!(fs::read(path.join("src/stock")).unwrap(), [i as u8]);
            });
        }
    });
    assert_eq!(git(p.history(), &["show", "main:src/stock"]), "base");
}

#[test]
fn a_stale_publisher_must_review_the_new_target_before_combining_changes() {
    let (temp, mut p) = project();
    let first = allocate(&mut p, 1);
    let second = allocate(&mut p, 2);
    fs::write(first.join("src/stock"), "updated").unwrap();
    fs::write(second.join("src/cart"), "cart").unwrap();
    append(&first, DECISION);
    let base = p.target().unwrap().clone();
    let candidates = [1, 2].map(|n| p.retain(job(n), |_| true).unwrap());
    let inputs = [1, 2].map(|n| p.inputs(job(n)).unwrap());
    let ready = Barrier::new(2);
    let host = Mutex::new(&mut p);
    let outcomes = thread::scope(|scope| {
        [0, 1]
            .map(|i| {
                let (host, ready, input) = (&host, &ready, &inputs[i]);
                scope.spawn(move || {
                    ready.wait();
                    host.lock()
                        .unwrap()
                        .integrate(job(i as u32 + 1), input, |_| true)
                })
            })
            .map(|h| h.join().unwrap())
    });
    let winner = outcomes.iter().position(Result::is_ok).unwrap();
    let loser = 1 - winner;
    assert_eq!(outcomes[loser], Err(Error::Stale));
    let next = job(loser as u32 + 1);
    let review = p.inputs(next).unwrap();
    assert_eq!(review.base, base);
    assert_eq!(review.candidate, candidates[loser]);
    assert_eq!(review.target, outcomes[winner].as_ref().unwrap().result);
    let receipt = p.integrate(next, &review, |_| true).unwrap();
    assert_eq!(
        p.integrate(next, &review, |_| panic!("replay")),
        Ok(receipt.clone())
    );
    assert_eq!(p.target().unwrap(), &receipt.result);
    git(
        temp.path(),
        &[
            "clone",
            "--no-local",
            "--no-hardlinks",
            "project/history.git",
            "clone",
        ],
    );
    let clone = temp.path().canonicalize().unwrap().join("clone");
    assert_eq!(git(&clone, &["rev-parse", "HEAD"]), receipt.result.id());
    assert_eq!(
        git(&clone, &["show", "-s", "--format=%P"]),
        format!("{} {}", review.target.id(), review.candidate.id())
    );
    let note: serde_json::Value =
        serde_json::from_str(&git(&clone, &["show", "-s", "--format=%B"])).unwrap();
    assert_eq!(note["base"], base.id());
    assert_eq!(note["actor"], serde_json::json!(next.binding.actor));
    assert_eq!(note["operation"], serde_json::json!(next.operation));
    assert_eq!(fs::read(clone.join("src/cart")).unwrap(), b"cart");
    assert_eq!(fs::read(clone.join("src/stock")).unwrap(), b"updated");
    let store = Store::open(&clone).unwrap();
    assert_eq!(
        store.read().unwrap().records().first().unwrap()["text"],
        "Only offer items that can be fulfilled."
    );
    assert_eq!(git(&clone, &["status", "--porcelain"]), "");
}

#[test]
fn overlapping_edits_keep_both_candidates() {
    let (_temp, mut p) = project();
    for n in 1..=2 {
        let dir = allocate(&mut p, n);
        fs::write(dir.join("src/stock"), format!("rule {n}")).unwrap();
        p.retain(job(n), |_| true).unwrap();
    }
    let first = p.inputs(job(1)).unwrap();
    let published = p.integrate(job(1), &first, |_| true).unwrap();
    let second = p.inputs(job(2)).unwrap();
    assert_eq!(p.integrate(job(2), &second, |_| true), Err(Error::Conflict));
    assert_eq!(p.target().unwrap(), &published.result);
    assert_eq!(git(p.history(), &["show", "task-1:src/stock"]), "rule 1");
    assert_eq!(git(p.history(), &["show", "task-2:src/stock"]), "rule 2");
}

#[test]
fn divergent_decisions_block_disjoint_source_changes() {
    let (_temp, mut p) = project();
    for n in 1..=2 {
        let path = allocate(&mut p, n);
        fs::write(path.join(format!("file{n}")), "source").unwrap();
        let mut records: serde_json::Value = serde_json::from_slice(DECISION).unwrap();
        records[0]["text"] = serde_json::json!(format!("Choice {n}"));
        append(&path, &serde_json::to_vec(&records).unwrap());
        p.retain(job(n), |_| true).unwrap();
    }
    let first = p.inputs(job(1)).unwrap();
    p.integrate(job(1), &first, |_| true).unwrap();
    let second = p.inputs(job(2)).unwrap();
    assert_eq!(
        p.integrate(job(2), &second, |_| true),
        Err(Error::Metadata(mythic_store::Error::Conflict))
    );
    assert_eq!(p.target().unwrap(), &second.target);
}

#[test]
fn dirty_checkout_cannot_be_adopted_as_a_project() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().canonicalize().unwrap().join("dirty");
    fs::create_dir_all(path.join(".git")).unwrap();
    fs::write(path.join(".git/index"), b"index").unwrap();
    fs::write(path.join("note"), b"dirty").unwrap();
    assert!(Project::create(&path, sources()).is_err());
    assert_eq!(fs::read(path.join(".git/index")).unwrap(), b"index");
    assert_eq!(fs::read(path.join("note")).unwrap(), b"dirty");
}

#[test]
fn revoked_allocation_leaves_no_task_or_staging_directory() {
    let (_temp, mut p) = project();
    let base = p.target().unwrap().clone();
    let mut calls = 0;
    assert_eq!(
        p.allocate(job(1), &base, |_| {
            calls += 1;
            calls == 1
        }),
        Err(Error::Denied)
    );
    assert_eq!(p.history().parent().unwrap().read_dir().unwrap().count(), 1);
    assert!(allocate(&mut p, 1).is_dir());
}

#[test]
fn neither_task_nor_operation_is_reassigned_after_cleanup() {
    let (_temp, mut p) = project();
    let base = p.target().unwrap().clone();
    let path = allocate(&mut p, 1);
    p.cleanup(job(1), |_| true).unwrap();
    p.cleanup(job(1), |_| panic!("repeat")).unwrap();
    assert!(!path.exists());
    for repeated in [
        Job {
            operation: job(1).operation,
            ..job(2)
        },
        Job {
            binding: job(1).binding,
            ..job(2)
        },
    ] {
        assert_eq!(p.allocate(repeated, &base, |_| true), Err(Error::Conflict));
    }
}

#[test]
fn cleanup_refuses_changed_ownership_and_unconfirmed_stop() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    let other = allocate(&mut p, 2);
    let mut wrong = job(1);
    wrong.operation.revision += 1;
    assert_eq!(p.cleanup(wrong, |_| true), Err(Error::Stale));
    assert_eq!(p.cleanup(job(1), |_| false), Err(Error::Denied));
    assert!(path.exists());
    p.cleanup(job(1), |_| true).unwrap();
    assert!(other.join("src/stock").is_file());
}

#[test]
fn dirty_ignored_and_untracked_bytes_survive_cleanup() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    fs::write(path.join(".gitignore"), "private").unwrap();
    let candidate = p.retain(job(1), |_| true).unwrap();
    fs::write(path.join("private"), "untracked").unwrap();
    assert_eq!(p.cleanup(job(1), |_| true), Err(Error::Stale));
    assert_eq!(fs::read(path.join("private")).unwrap(), b"untracked");
    assert_eq!(git(p.history(), &["rev-parse", "task-1"]), candidate.id());
}

#[test]
fn substituted_directory_during_cleanup_stays_untouched() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    let original = path.with_extension("original");
    let mut calls = 0;
    let result = p.cleanup(job(1), |_| {
        calls += 1;
        if calls == 2 {
            fs::rename(&path, &original).unwrap();
            fs::create_dir(&path).unwrap();
            fs::write(path.join("user"), b"preserve").unwrap();
        }
        true
    });
    assert_eq!(result, Err(Error::Stale));
    assert_eq!(fs::read(path.join("user")).unwrap(), b"preserve");
    assert_eq!(fs::read(original.join("src/stock")).unwrap(), b"base");
}

#[test]
fn linked_content_never_enters_history_or_cleanup() {
    let (temp, mut p) = project();
    let outside = temp.path().join("outside");
    fs::write(&outside, b"private").unwrap();
    let path = allocate(&mut p, 1);
    let link = path.join("linked");
    symlink(&outside, &link).unwrap();
    assert_eq!(p.retain(job(1), |_| true), Err(Error::Unsafe));
    assert!(p.cleanup(job(1), |_| true).is_err());
    fs::remove_file(&link).unwrap();
    fs::hard_link(&outside, &link).unwrap();
    assert_eq!(p.retain(job(1), |_| true), Err(Error::Unsafe));
    assert_eq!(fs::read(outside).unwrap(), b"private");
}

#[test]
fn unsafe_input_names_fail_before_allocation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap().join("project");
    for name in [
        "../outside",
        "/absolute",
        "src/.GiT/config",
        ".gitattributes",
        ".mythic/local/cache",
        ".mythic/.pending",
        "src//file",
    ] {
        let mut files = sources();
        files.insert(name.into(), files["src/stock"].clone());
        assert!(
            matches!(Project::create(&root, files), Err(Error::Unsafe)),
            "{name}"
        );
        assert!(!root.exists());
    }
}

#[test]
fn oversize_or_unsafe_files_are_preserved_on_refusal() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    let file = path.join("huge");
    fs::File::create(&file).unwrap().set_len(1_048_577).unwrap();
    assert_eq!(p.retain(job(1), |_| true), Err(Error::Limit));
    assert_eq!(p.cleanup(job(1), |_| true), Err(Error::Limit));
    assert_eq!(file.metadata().unwrap().len(), 1_048_577);
}

#[test]
fn revoked_publication_leaves_target_and_candidate_intact() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    fs::write(path.join("src/stock"), b"new").unwrap();
    p.retain(job(1), |_| true).unwrap();
    let inputs = p.inputs(job(1)).unwrap();
    let mut count = 0;
    let result = p.integrate(job(1), &inputs, |effect| {
        if let Effect::Publish { files, .. } = effect {
            assert_eq!(&*files["src/stock"].bytes, b"new");
            count += 1;
        }
        count < 2
    });
    assert_eq!(result, Err(Error::Denied));
    assert_eq!(p.target().unwrap(), &inputs.target);
    assert_eq!(p.retain(job(1), |_| true).unwrap(), inputs.candidate);
}

#[test]
fn changed_workspace_during_final_review_invalidates_publication() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    p.retain(job(1), |_| true).unwrap();
    let inputs = p.inputs(job(1)).unwrap();
    let mut count = 0;
    let result = p.integrate(job(1), &inputs, |effect| {
        if matches!(effect, Effect::Publish { .. }) {
            count += 1;
            if count == 2 {
                fs::write(path.join("src/stock"), "late").unwrap();
            }
        }
        true
    });
    assert_eq!(result, Err(Error::Stale));
    assert_eq!(p.target().unwrap(), &inputs.target);
    assert_eq!(p.cleanup(job(1), |_| true), Err(Error::Stale));
}

#[test]
fn metadata_denial_cannot_publish_source() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    append(&path, DECISION);
    fs::write(path.join("src/stock"), "changed").unwrap();
    p.retain(job(1), |_| true).unwrap();
    let inputs = p.inputs(job(1)).unwrap();
    assert_eq!(
        p.integrate(job(1), &inputs, |effect| !matches!(
            effect,
            Effect::Reconcile { .. }
        )),
        Err(Error::Metadata(mythic_store::Error::Denied))
    );
    assert_eq!(p.target().unwrap(), &inputs.target);
}

#[test]
fn uncertain_ref_update_blocks_retry_and_cleanup() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    p.retain(job(1), |_| true).unwrap();
    let inputs = p.inputs(job(1)).unwrap();
    let lock = p.history().join("refs/heads/main.lock");
    // Inject contention after fsck. Some versions of Git reject the lock
    // during verification, before the ambiguous ref update is attempted.
    assert_eq!(
        p.integrate(job(1), &inputs, |effect| {
            if matches!(
                effect,
                Effect::Publish {
                    result: Some(_),
                    ..
                }
            ) {
                fs::write(&lock, b"other publisher").unwrap();
            }
            true
        }),
        Err(Error::Uncertain)
    );
    assert_eq!(
        p.integrate(job(1), &inputs, |_| true),
        Err(Error::Uncertain)
    );
    assert_eq!(p.cleanup(job(1), |_| true), Err(Error::Uncertain));
    assert_eq!(fs::read(lock).unwrap(), b"other publisher");
    assert!(path.exists());
    assert_eq!(git(p.history(), &["rev-parse", "main"]), inputs.target.id());
}

#[test]
fn missing_retained_blob_blocks_removal_of_the_only_task_copy() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    fs::write(path.join("src/stock"), "preserve").unwrap();
    p.retain(job(1), |_| true).unwrap();
    let id = git(p.history(), &["rev-parse", "task-1:src/stock"]);
    let (dir, name) = id.split_at(2);
    fs::remove_file(p.history().join("objects").join(dir).join(name)).unwrap();
    assert_eq!(p.cleanup(job(1), |_| true), Err(Error::Git));
    assert_eq!(p.remaining().next(), Some((job(1), path.as_path())));
    assert_eq!(fs::read(path.join("src/stock")).unwrap(), b"preserve");
}

#[test]
fn removal_releases_only_the_retained_workspace() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    fs::write(path.join("src/stock"), "retain").unwrap();
    let retained = p.retain(job(1), |_| true).unwrap();
    p.cleanup(
        job(1),
        |effect| matches!(effect,Effect::Remove{retained:commit,..} if commit==&retained),
    )
    .unwrap();
    assert!(!path.exists());
    assert_eq!(p.remaining().count(), 0);
    assert_eq!(git(p.history(), &["show", "task-1:src/stock"]), "retain");
}

#[test]
fn swapped_history_directory_is_never_used_as_git_control() {
    let (_temp, p) = project();
    let original = p.history().with_extension("original");
    fs::rename(p.history(), original).unwrap();
    fs::create_dir(p.history()).unwrap();
    assert_eq!(p.target(), Err(Error::Stale));
}

#[test]
fn a_changed_target_ref_fences_publication() {
    let (_temp, mut p) = project();
    allocate(&mut p, 1);
    let candidate = p.retain(job(1), |_| true).unwrap();
    let inputs = p.inputs(job(1)).unwrap();
    let history = p.history().to_owned();
    let result = p.integrate(job(1), &inputs, |effect| {
        if matches!(
            effect,
            Effect::Publish {
                result: Some(_),
                ..
            }
        ) {
            git(
                &history,
                &[
                    "update-ref",
                    "refs/heads/main",
                    candidate.id(),
                    inputs.target.id(),
                ],
            );
        }
        true
    });
    assert_eq!(result, Err(Error::Stale));
    assert_eq!(git(&history, &["rev-parse", "main"]), candidate.id());
}

#[test]
fn a_denied_inspection_does_not_read_task_content() {
    let (_temp, mut p) = project();
    let root = allocate(&mut p, 1);
    symlink("/does-not-exist", root.join("unreadable")).unwrap();
    assert_eq!(
        p.retain(job(1), |effect| !matches!(effect, Effect::Inspect { .. })),
        Err(Error::Denied)
    );
}

#[test]
fn deletion_requires_review_and_keeps_the_previous_version() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    fs::remove_file(path.join("src/stock")).unwrap();
    fs::remove_dir(path.join("src")).unwrap();
    p.retain(job(1), |_| true).unwrap();
    let inputs = p.inputs(job(1)).unwrap();
    let result = p
        .integrate(job(1), &inputs, |effect| match effect {
            Effect::Publish { files, .. } => !files.contains_key("src/stock"),
            _ => true,
        })
        .unwrap();
    assert_eq!(git(p.history(), &["show", "main^1:src/stock"]), "base");
    assert_eq!(
        git(
            p.history(),
            &["ls-tree", "-r", "--name-only", result.result.id()]
        ),
        ".mythic/.gitignore"
    );
}

#[test]
fn stale_candidate_ref_cannot_be_replayed_or_cleaned_up() {
    let (_temp, mut p) = project();
    let path = allocate(&mut p, 1);
    let candidate = p.retain(job(1), |_| true).unwrap();
    let base = p.target().unwrap();
    git(
        p.history(),
        &["update-ref", "refs/heads/task-1", base.id(), candidate.id()],
    );
    assert_eq!(p.retain(job(1), |_| true), Err(Error::Stale));
    assert_eq!(p.cleanup(job(1), |_| true), Err(Error::Stale));
    assert!(path.exists());
}
