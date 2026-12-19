// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Real Git is confined to disposable, synthetic fixtures. Production never runs it.
use mythic_store::{Store, content_id};
use mythic_watch::{Error, Observer, Rename, Snapshot, Update};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Barrier,
    thread,
    time::{Duration, Instant},
};
use tempfile::{TempDir, tempdir};

const ORIGINAL: &[u8] = include_bytes!("../fixtures/catalog.txt");
const RECORDS: &[u8] = include_bytes!("../../mythic-store/fixtures/records.json");
const PATHS: &[&str] = &["catalog.txt", "moved.txt", "src/copy.txt"];

struct Repo {
    _temp: TempDir,
    root: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let temp = tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let repo = Self { _temp: temp, root };
        repo.git(&["init", "-q", "-b", "main", "--template="]);
        let store = Store::create(&repo.root).unwrap();
        store
            .publish(store.read().unwrap().id(), RECORDS, |_| true)
            .unwrap();
        repo.write("catalog.txt", ORIGINAL);
        repo.write("unrelated", "clean");
        repo.git(&["add", "--", "."]);
        repo.git(&["commit", "-qm", "catalog"]);
        repo.write("unrelated", "unsaved");
        fs::create_dir(repo.path("src")).unwrap();
        repo
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) {
        fs::write(self.path(name), bytes).unwrap();
    }

    fn git(&self, args: &[&str]) {
        let mut child = Command::new("/usr/bin/git")
            .current_dir(&self.root)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &self.root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_ALLOW_PROTOCOL", "")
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
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success(), "{args:?}: {status}");
                return;
            }
            if start.elapsed() > Duration::from_secs(10) {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("Git fixture timed out");
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn protected(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn capture(path: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
            if path.is_dir() {
                for entry in fs::read_dir(path).unwrap() {
                    capture(&entry.unwrap().path(), files);
                }
            } else {
                files.insert(path.to_owned(), fs::read(path).unwrap());
            }
        }
        let mut files = BTreeMap::new();
        for path in [".git/HEAD", ".git/index", ".git/refs", "unrelated"] {
            capture(&self.path(path), &mut files);
        }
        files
    }

    fn read_only<T>(&self, operation: impl FnOnce() -> T) -> T {
        let before = self.protected();
        let result = operation();
        assert_eq!(before, self.protected());
        result
    }

    fn observer(&self) -> Observer {
        self.read_only(|| Observer::open(&self.root, PATHS).unwrap())
    }

    fn scan(&self, observer: &mut Observer) -> Update {
        let update = self.read_only(|| observer.rescan().unwrap());
        let snapshot = &update.observed;
        assert_eq!(observer.current(), Some(snapshot));
        for path in PATHS {
            let expected = fs::read(self.path(path)).ok();
            let source = snapshot.sources().get(*path);
            assert_eq!(source.map(|s| s.bytes.as_slice()), expected.as_deref());
            assert_eq!(
                source.map(|s| &s.digest),
                expected.as_deref().map(content_id).as_ref()
            );
        }
        let head = fs::read_to_string(self.path(".git/HEAD")).unwrap();
        let reference = head.trim().strip_prefix("ref: ");
        assert_eq!(snapshot.git().reference.as_deref(), reference);
        let commit = reference.map_or_else(
            || head.clone(),
            |r| fs::read_to_string(self.path(".git").join(r)).unwrap(),
        );
        assert_eq!(snapshot.git().commit, commit.trim());
        assert_eq!(
            snapshot.git().index_digest,
            content_id(&fs::read(self.path(".git/index")).unwrap())
        );
        assert_eq!(
            snapshot.store().id(),
            Store::open(&self.root).unwrap().read().unwrap().id()
        );
        update
    }
}

#[test]
fn silent_edit_and_staging_invalidate_different_inputs() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    assert!(watcher.current().is_none());
    let first = repo.scan(&mut watcher).observed;
    assert_eq!(repo.scan(&mut watcher).observed, first);
    repo.write("catalog.txt", "stock >= 0\n");
    let edit = repo.scan(&mut watcher);
    assert_eq!(edit.changed_paths, ["catalog.txt"]);
    assert_eq!(edit.previous.as_ref(), Some(&first));
    assert_ne!(edit.observed, first);
    assert_eq!(edit.observed.git(), first.git());
    assert_eq!(edit.observed.store().id(), first.store().id());
    repo.git(&["add", "--", "catalog.txt"]);
    let staged = repo.scan(&mut watcher);
    assert!(staged.changed_paths.is_empty());
    assert_ne!(staged.observed.git().index_digest, first.git().index_digest);
    assert_eq!(staged.observed.git().commit, first.git().commit);
    repo.write("catalog.txt", ORIGINAL);
    let unstaged = repo.scan(&mut watcher);
    assert_eq!(unstaged.observed.git(), staged.observed.git());
    assert_ne!(unstaged.observed, first);
}

#[test]
fn delayed_analysis_keeps_original_bytes_and_generation() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let request = repo.scan(&mut watcher).observed;
    let ready = Barrier::new(2);
    thread::scope(|scope| {
        let late = scope.spawn(|| {
            request.analyze(|snapshot| {
                ready.wait();
                content_id(&snapshot.sources()["catalog.txt"].bytes)
            })
        });
        repo.write("catalog.txt", "changed");
        let current = repo
            .scan(&mut watcher)
            .observed
            .analyze(Snapshot::generation);
        ready.wait();
        let old = late.join().unwrap();
        assert_eq!(old.value(), &content_id(ORIGINAL));
        assert!(old.snapshot().generation() < *current.value());
        assert!(!old.is_current(&watcher));
        assert!(current.is_current(&watcher));
        let mut other = repo.observer();
        repo.scan(&mut other);
        assert!(!current.is_current(&other));
    });
}

#[test]
fn same_pinned_file_verifies_a_move_even_among_copies() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    repo.scan(&mut watcher);
    fs::rename(repo.path("catalog.txt"), repo.path("src/copy.txt")).unwrap();
    repo.write("moved.txt", ORIGINAL);
    let moved = repo.scan(&mut watcher);
    assert_eq!(
        moved.changed_paths,
        ["catalog.txt", "moved.txt", "src/copy.txt"]
    );
    assert_eq!(
        moved.renames,
        [Rename::Verified {
            from: "catalog.txt".into(),
            to: "src/copy.txt".into()
        }]
    );
}

#[test]
fn identical_copies_cannot_prove_continuity() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    repo.scan(&mut watcher);
    fs::remove_file(repo.path("catalog.txt")).unwrap();
    repo.write("moved.txt", ORIGINAL);
    repo.write("src/copy.txt", ORIGINAL);
    assert_eq!(
        repo.scan(&mut watcher).renames,
        [Rename::Ambiguous {
            from: "catalog.txt".into(),
            candidates: vec!["moved.txt".into(), "src/copy.txt".into()],
        }]
    );
}

#[test]
fn moving_and_editing_does_not_verify_the_original_bytes() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    repo.scan(&mut watcher);
    fs::rename(repo.path("catalog.txt"), repo.path("moved.txt")).unwrap();
    repo.write("moved.txt", "different");
    assert!(repo.scan(&mut watcher).renames.is_empty());
}

#[test]
fn history_rewrites_and_missing_source_preserve_decision_revision() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let original = repo.scan(&mut watcher).observed;
    let decision = &original.store().records()[0];
    assert_eq!(decision["kind"], "decision");
    assert_eq!(decision["revision"], 1);
    repo.git(&["switch", "-qc", "topic"]);
    repo.write("catalog.txt", "topic");
    repo.git(&["commit", "-qm", "change", "--", "catalog.txt"]);
    let topic = repo.scan(&mut watcher).observed;
    repo.git(&["switch", "-q", "main"]);
    repo.git(&["commit", "-qm", "base", "--allow-empty"]);
    repo.git(&["switch", "-q", "topic"]);
    // Rebase requires a clean tracked tree. Keep separate unrelated untracked work.
    repo.git(&["restore", "--", "unrelated"]);
    repo.write("scratch", "untracked");
    repo.git(&["rebase", "-q", "main"]);
    repo.write("unrelated", "unsaved");
    let rebased = repo.scan(&mut watcher).observed;
    assert_ne!(rebased.git().commit, topic.git().commit);
    repo.git(&["switch", "-q", "main"]);
    repo.git(&["merge", "--squash", "topic"]);
    repo.git(&["commit", "-qm", "squashed"]);
    let squashed = repo.scan(&mut watcher).observed;
    assert_ne!(squashed.git().commit, rebased.git().commit);
    repo.git(&["update-ref", "refs/heads/main", &original.git().commit]);
    fs::remove_file(repo.path("catalog.txt")).unwrap();
    let forced = repo.scan(&mut watcher).observed;
    assert_eq!(forced.git().commit, original.git().commit);
    assert!(!forced.sources().contains_key("catalog.txt"));
    for snapshot in [topic, rebased, squashed, forced] {
        assert_eq!(snapshot.store().records()[0]["id"], decision["id"]);
        assert_eq!(
            snapshot.store().records()[0]["revision"],
            decision["revision"]
        );
    }
    assert_eq!(fs::read(repo.path("scratch")).unwrap(), b"untracked");
}

#[test]
fn event_loss_between_passes_requires_a_whole_new_scan() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let old = repo.scan(&mut watcher).observed.analyze(|_| ());
    let events = watcher.invalidator();
    for _ in 0..10000 {
        events.invalidate();
    }
    assert!(watcher.current().is_none());
    let scan = repo.read_only(|| watcher.begin_scan().unwrap());
    events.invalidate();
    assert!(matches!(
        repo.read_only(|| scan.finish()),
        Err(Error::ChangedDuringScan)
    ));
    assert!(!old.is_current(&watcher));
    assert!(watcher.current().is_none());
    let stable = repo.scan(&mut watcher);
    assert!(stable.changed_paths.is_empty());
    assert!(!old.is_current(&watcher));
}

#[test]
fn racing_write_and_ref_movement_discard_partial_scans() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let original = repo.scan(&mut watcher).observed;
    let scan = repo.read_only(|| watcher.begin_scan().unwrap());
    repo.write("catalog.txt", "stock < 0\n");
    assert!(matches!(
        repo.read_only(|| scan.finish()),
        Err(Error::ChangedDuringScan)
    ));
    assert!(watcher.current().is_none());
    let scan = repo.read_only(|| watcher.begin_scan().unwrap());
    repo.git(&["commit", "-qm", "external", "--allow-empty"]);
    assert!(matches!(
        repo.read_only(|| scan.finish()),
        Err(Error::ChangedDuringScan)
    ));
    assert!(watcher.current().is_none());
    let recovered = repo.scan(&mut watcher);
    assert_eq!(recovered.previous, Some(original));
    assert_eq!(recovered.changed_paths, ["catalog.txt"]);
}

#[test]
fn link_substitution_between_passes_cannot_redirect_a_read() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let original = repo.scan(&mut watcher).observed;
    let scan = repo.read_only(|| watcher.begin_scan().unwrap());
    fs::rename(repo.path("catalog.txt"), repo.path("saved")).unwrap();
    symlink(repo.path("unrelated"), repo.path("catalog.txt")).unwrap();
    assert!(matches!(
        repo.read_only(|| scan.finish()),
        Err(Error::UnsafePath)
    ));
    assert!(watcher.current().is_none());
    fs::remove_file(repo.path("catalog.txt")).unwrap();
    fs::rename(repo.path("saved"), repo.path("catalog.txt")).unwrap();
    assert_ne!(repo.scan(&mut watcher).observed, original);
}

#[test]
fn unsafe_roots_and_unapproved_path_forms_are_refused() {
    let repo = Repo::new();
    symlink(&repo.root, repo.path("alias")).unwrap();
    for root in [repo.path("alias"), repo.path("src/.."), PathBuf::from(".")] {
        assert!(repo.read_only(|| Observer::open(&root, PATHS)).is_err());
    }
    for name in [
        "",
        ".",
        "../secret",
        "/etc/passwd",
        "src/../x",
        "a//b",
        ".GIT/config",
        ".mythic/local/token",
        "x\0",
    ] {
        assert!(matches!(
            repo.read_only(|| Observer::open(&repo.root, &[name])),
            Err(Error::UnsafePath)
        ));
    }
    assert!(matches!(
        Observer::open(&repo.root, &["x"; 65]),
        Err(Error::Limit)
    ));
}

#[test]
fn directory_links_hard_links_and_special_files_are_refused() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    fs::remove_dir(repo.path("src")).unwrap();
    symlink(&repo.root, repo.path("src")).unwrap();
    assert!(repo.read_only(|| watcher.rescan()).is_err());
    fs::remove_file(repo.path("src")).unwrap();
    fs::hard_link(repo.path("unrelated"), repo.path("moved.txt")).unwrap();
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::UnsafePath)
    ));
    fs::remove_file(repo.path("moved.txt")).unwrap();
    let _socket = std::os::unix::net::UnixListener::bind(repo.path("moved.txt")).unwrap();
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::UnsafePath)
    ));
    assert!(watcher.current().is_none());
}

#[test]
fn unsafe_permissions_and_oversized_files_leave_no_current_evidence() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    repo.scan(&mut watcher);
    fs::set_permissions(repo.path("catalog.txt"), fs::Permissions::from_mode(0o666)).unwrap();
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::UnsafePath)
    ));
    fs::set_permissions(repo.path("catalog.txt"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::File::create(repo.path("moved.txt"))
        .unwrap()
        .set_len(1_048_577)
        .unwrap();
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::Limit)
    ));
    assert!(watcher.current().is_none());
}

#[test]
fn detached_head_is_observed_but_traversal_and_missing_refs_fail_closed() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let branch = repo.scan(&mut watcher).observed;
    repo.git(&["switch", "--detach", "-q"]);
    let detached = repo.scan(&mut watcher).observed;
    assert_eq!(detached.git().reference, None);
    assert_eq!(detached.git().commit, branch.git().commit);
    assert_ne!(branch, detached);
    for head in [
        "ref: refs/heads/../../config\n",
        "ref: refs/heads/missing\n",
        "not-an-object\n",
    ] {
        repo.write(".git/HEAD", head);
        assert!(matches!(
            repo.read_only(|| watcher.rescan()),
            Err(Error::UnsupportedGit)
        ));
        assert!(watcher.current().is_none());
    }
}

#[test]
fn incomplete_index_cannot_confirm_a_prior_scan() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    repo.scan(&mut watcher);
    repo.write(".git/index", b"DIRC");
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::UnsupportedGit)
    ));
    assert!(watcher.current().is_none());
}

#[test]
fn invalid_store_cannot_replace_valid_history() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let original = repo.scan(&mut watcher).observed;
    repo.write(".mythic/001.json", "[");
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::Store(_))
    ));
    assert!(watcher.current().is_none());
    repo.write(".mythic/001.json", RECORDS);
    let update = repo.scan(&mut watcher);
    assert_ne!(update.observed.store().id(), original.store().id());
    assert_eq!(
        update.observed.store().records(),
        original.store().records()
    );
    assert_eq!(update.observed.git(), original.git());
    assert!(update.changed_paths.is_empty());
}

#[test]
fn replacement_checkout_cannot_reuse_approval() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    repo.scan(&mut watcher);
    fs::rename(repo.path(".git"), repo.path("prior")).unwrap();
    fs::create_dir(repo.path(".git")).unwrap();
    assert!(matches!(watcher.rescan(), Err(Error::ChangedDuringScan)));
    assert!(watcher.current().is_none());
}

#[test]
fn interrupted_and_locked_scans_fence_prior_results_even_without_edits() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let initial = repo.scan(&mut watcher).observed;
    drop(repo.read_only(|| watcher.begin_scan().unwrap()));
    assert!(watcher.current().is_none());
    repo.write(".git/index.lock", "pending");
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::ChangedDuringScan)
    ));
    assert_eq!(fs::read(repo.path(".git/index.lock")).unwrap(), b"pending");
    fs::remove_file(repo.path(".git/index.lock")).unwrap();
    let recovered = repo.scan(&mut watcher);
    assert_ne!(recovered.observed, initial);
    assert!(recovered.changed_paths.is_empty());
}

#[test]
fn replacing_a_file_with_identical_bytes_starts_another_generation() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    let first = repo.scan(&mut watcher).observed;
    repo.write("replacement", ORIGINAL);
    fs::rename(repo.path("replacement"), repo.path("catalog.txt")).unwrap();
    let update = repo.scan(&mut watcher);
    assert_ne!(update.observed, first);
    assert_eq!(update.changed_paths, ["catalog.txt"]);
    assert!(update.renames.is_empty());
}

#[test]
fn unapproved_sources_and_git_configuration_are_never_interpreted() {
    let repo = Repo::new();
    repo.write(".git/config", "[invalid configuration");
    symlink("missing", repo.path("excluded")).unwrap();
    let mut watcher = repo.observer();
    let initial = repo.scan(&mut watcher).observed;
    repo.write("unrelated", "more unsaved work");
    assert_eq!(repo.scan(&mut watcher).observed, initial);
    assert_eq!(initial.sources().len(), 1);
}

#[test]
fn a_ref_cannot_redirect_observation_through_a_link() {
    let repo = Repo::new();
    let mut watcher = repo.observer();
    repo.scan(&mut watcher);
    let branch = repo.path(".git/refs/heads/main");
    fs::rename(&branch, repo.path("elsewhere")).unwrap();
    symlink(repo.path("elsewhere"), &branch).unwrap();
    assert!(matches!(
        repo.read_only(|| watcher.rescan()),
        Err(Error::UnsafePath)
    ));
    assert!(watcher.current().is_none());
}
