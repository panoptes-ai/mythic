// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

#[path = "../fixtures/host.rs"]
mod host;

use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::{
        fs::{PermissionsExt, symlink},
        net::{UnixListener, UnixStream},
    },
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use host::*;
use mythic_audit::Integrity;
use mythic_recovery::{
    Access, Effect, End, Error, Gap, Host, Integration, Launch, Outcome, Probe, Process,
    Publication, Resume, Revision, Revisions, Session, Status, Target,
};
use mythic_workspace::{Effect as WorkspaceEffect, Project};

const LIMIT: Duration = Duration::from_secs(12);
const TICK: Duration = Duration::from_millis(5);

// Test-only processes. No child inherits host credentials or output streams.
struct Helper(Child);

impl Helper {
    fn spawn(root: &Path, role: &str) -> Self {
        Self(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "child_process"])
                .current_dir(root)
                .env_clear()
                .env("MYTHIC_RESTART_FIXTURE", role)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    }

    fn barrier(&mut self, root: &Path, name: &str) {
        let start = Instant::now();
        while !root.join(name).exists() {
            assert!(start.elapsed() < LIMIT, "timeout at {name}");
            assert!(
                self.0.try_wait().unwrap().is_none(),
                "early exit before {name}"
            );
            thread::sleep(TICK);
        }
    }

    fn check(root: &Path, expected: &str) {
        let mut child = Self::spawn(root, expected);
        let start = Instant::now();
        loop {
            if let Some(status) = child.0.try_wait().unwrap() {
                assert!(status.success(), "{expected}: {status}");
                break;
            }
            assert!(start.elapsed() < LIMIT, "timeout checking {expected}");
            thread::sleep(TICK);
        }
    }

    fn interrupt(mut self) {
        self.0.kill().unwrap();
        assert!(!self.0.wait().unwrap().success());
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        if self.0.try_wait().unwrap().is_none() {
            self.0.kill().unwrap();
        }
        self.0.wait().unwrap();
    }
}

fn mark(name: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(name)
        .unwrap();
    file.write_all(b"1").unwrap();
    file.sync_all().unwrap();
}

fn barrier(at: &str, stop: &str) {
    if at == stop {
        mark("ready");
        thread::sleep(LIMIT);
        panic!("parent failed to interrupt");
    }
}

// Only the supervisor creates the private socket directory. Each connection
// answers a fresh liveness query, and only a returned live channel can attach.
fn provider() {
    let listener = UnixListener::bind("peer").unwrap();
    listener.set_nonblocking(true).unwrap();
    mark("listening");
    let started = Instant::now();
    while started.elapsed() < LIMIT {
        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(TICK);
                continue;
            }
            Err(e) => panic!("fixture listener: {e}"),
        };
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(LIMIT)).unwrap();
        stream.set_write_timeout(Some(LIMIT)).unwrap();
        let mut query = [0];
        while started.elapsed() < LIMIT && stream.read_exact(&mut query).is_ok() {
            match query[0] {
                b'?' => {
                    stream.write_all(&std::process::id().to_be_bytes()).unwrap();
                    stream.write_all(&[7, 8, 9]).unwrap();
                }
                b'+' => {
                    mark("attached");
                    stream.write_all(b"!").unwrap();
                }
                _ => panic!("unexpected request"),
            }
        }
    }
}

struct SocketHost;

impl Host for SocketHost {
    type Channel = UnixStream;

    fn current(&mut self, expected: Launch) -> Option<Access> {
        (expected == launch()).then(access)
    }

    fn probe(&mut self) -> Probe<UnixStream> {
        let Ok(stream) = UnixStream::connect("peer") else {
            return Probe::Unknown;
        };
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        match self.confirm(&stream) {
            Some((p, s)) => Probe::Connected(p, s, stream),
            None => Probe::Unknown,
        }
    }

    fn confirm(&mut self, mut stream: &UnixStream) -> Option<(Process, Session)> {
        stream.write_all(b"?").ok()?;
        let mut pid = [0; 4];
        let mut tags = [0; 3];
        stream.read_exact(&mut pid).ok()?;
        stream.read_exact(&mut tags).ok()?;
        // The supervisor separately records the child it actually spawned.
        if fs::read("supervised").ok()? != pid {
            return None;
        }
        let [birth, provider, session_id] = tags.map(|n| id(n.into()));
        Some((
            Process {
                birth,
                ..process(u32::from_be_bytes(pid))
            },
            Session {
                provider,
                session: session_id,
                ..session()
            },
        ))
    }
}

fn run_host(stop: &str) {
    let root = Path::new(".");
    let dirs = Directories::create(root);
    let project = project(root);
    let writer = dirs.start(project.target().unwrap());
    barrier("launch", stop);
    let Probe::Connected(p, s, _) = SocketHost.probe() else {
        panic!("no peer")
    };
    let writer = writer.bind(p, s).unwrap();
    barrier("bound", stop);
    let writer = writer.pending(id(11)).unwrap();
    barrier("pending", stop);
    mark("effects");
    barrier("effect", stop);
    let writer = writer
        .observe(&claim(1), || {
            barrier("unanchored", stop);
            true
        })
        .unwrap();
    barrier("anchored", stop);
    let writer = writer.confirm(id(11), Outcome::Succeeded).unwrap();
    writer.end(End::Finished).unwrap();
    barrier("finished", stop);
}

fn reopen(expected: &str) {
    let dirs = Directories::open(Path::new("."));
    let recovery = reopen_when_free(dirs.stores(), launch(), None, &mut SocketHost).unwrap();
    assert_eq!(recovery.record.launch, launch());
    match expected {
        "live" => {
            let Status::Live(socket) = recovery.status() else {
                panic!("no attachment")
            };
            let mut socket = socket;
            socket.write_all(b"+").unwrap();
            let mut ack = [0];
            socket.read_exact(&mut ack).unwrap();
            assert_eq!(ack, *b"!");
        }
        "missing" => std::assert_matches!(recovery.status(), Status::Unknown(Gap::Unavailable)),
        "before" => std::assert_matches!(recovery.status(), Status::Unknown(Gap::Launch)),
        "suffix" => {
            std::assert_matches!(recovery.status(), Status::Unknown(Gap::Audit));
            assert_eq!(recovery.verification.integrity, Integrity::VerifiedPrefix);
            assert_eq!(recovery.verification.covered, 0);
        }
        "done" => {
            std::assert_matches!(recovery.status(), Status::Finished);
            assert_eq!(
                recovery.record.effect,
                Effect::Confirmed(id(11), Outcome::Succeeded)
            );
            assert_eq!(recovery.verification.covered, 1);
        }
        "uncertain" | "covered" => {
            std::assert_matches!(recovery.status(), Status::Unknown(Gap::Effect));
            assert_eq!(recovery.record.effect, Effect::Pending(id(11)));
            assert_eq!(
                recovery.verification.covered,
                u32::from(expected == "covered")
            );
        }
        _ => panic!("unexpected check"),
    }
}

#[test]
fn child_process() {
    let Ok(role) = std::env::var("MYTHIC_RESTART_FIXTURE") else {
        return;
    };
    assert!(Path::new("test-only").is_file());
    match role.as_str() {
        "provider" => provider(),
        "launch" | "bound" | "pending" | "effect" | "unanchored" | "anchored" | "finished" => {
            run_host(&role)
        }
        _ => reopen(&role),
    }
}

fn paused_at(stage: &str) -> (tempfile::TempDir, Helper, Helper) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    File::create(root.join("test-only")).unwrap();
    let mut peer = Helper::spawn(root, "provider");
    peer.barrier(root, "listening");
    fs::write(root.join("supervised"), peer.0.id().to_be_bytes()).unwrap();
    let mut host = Helper::spawn(root, stage);
    host.barrier(root, "ready");
    (temp, peer, host)
}

fn interrupted_at(stage: &str) -> (tempfile::TempDir, Helper) {
    let (temp, peer, host) = paused_at(stage);
    host.interrupt();
    (temp, peer)
}

#[test]
fn fresh_host_reattaches_to_the_same_live_provider_once() {
    let (temp, mut provider) = interrupted_at("bound");
    Helper::check(temp.path(), "live");
    assert!(provider.0.try_wait().unwrap().is_none());
    assert_eq!(fs::read(temp.path().join("attached")).unwrap(), b"1");
    provider.interrupt();
    Helper::check(temp.path(), "missing");
    assert!(!temp.path().join("effects").exists());
}

#[test]
fn provider_exit_before_identity_retention_cannot_supply_a_binding() {
    let (temp, provider, host) = paused_at("launch");
    provider.interrupt();
    host.interrupt();
    Helper::check(temp.path(), "before");
}

#[test]
fn provider_exit_during_audit_retention_never_resolves_the_effect() {
    for (stage, expected) in [("unanchored", "suffix"), ("anchored", "covered")] {
        let (temp, provider, host) = paused_at(stage);
        provider.interrupt();
        host.interrupt();
        Helper::check(temp.path(), expected);
        assert_eq!(fs::read(temp.path().join("effects")).unwrap(), b"1");
    }
}

#[test]
fn crash_after_intent_never_starts_a_missing_effect() {
    let (temp, _provider) = interrupted_at("pending");
    Helper::check(temp.path(), "uncertain");
    assert!(!temp.path().join("effects").exists());
}

#[test]
fn counted_effect_stays_unknown_across_two_boots_on_either_side_of_retention() {
    for (stage, expected) in [
        ("effect", "uncertain"),
        ("unanchored", "suffix"),
        ("anchored", "covered"),
    ] {
        let (temp, provider) = interrupted_at(stage);
        let root = temp.path();
        let audit = root.join("audit/history");
        let bytes = fs::read(&audit).unwrap();
        Helper::check(root, expected);
        provider.interrupt();
        Helper::check(root, expected);
        assert_eq!(fs::read(audit).unwrap(), bytes);
        assert_eq!(fs::read(root.join("effects")).unwrap(), b"1");
        assert!(!root.join("attached").exists());
    }
}

#[test]
fn confirmed_effect_survives_independent_host_and_provider_exit() {
    let (temp, provider) = interrupted_at("finished");
    provider.interrupt();
    Helper::check(temp.path(), "done");
    assert_eq!(fs::read(temp.path().join("effects")).unwrap(), b"1");
}

#[test]
fn stale_binding_or_another_launch_is_rejected_before_probing() {
    let f = Fixture::new();
    drop(f.bound());
    let mut variants = [launch(); 6];
    variants[0].id = id(300);
    variants[1].job.operation.revision += 1;
    variants[2].job.binding.task.0 = id(301);
    variants[3].job.binding.actor = id(302);
    variants[4].job.binding.intent.revision += 1;
    variants[5].job.binding.contract.revision += 1;
    let mut host = Supervisor::default();
    for changed in variants {
        assert!(matches!(
            reopen_when_free(f.dirs.stores(), changed, None, &mut host),
            Err(Error::Stale)
        ));
    }
    assert_eq!(host.probes, 0);
}

#[test]
fn reused_pid_and_cross_session_or_launch_proofs_never_attach() {
    let f = Fixture::new();
    drop(f.bound());
    let p = process(42);
    let s = session();
    for (observed, offered) in [
        (
            Process {
                birth: id(200),
                ..p
            },
            s,
        ),
        (
            Process {
                launch: id(201),
                ..p
            },
            s,
        ),
        (process(43), s),
        (
            p,
            Session {
                provider: id(202),
                ..s
            },
        ),
        (
            p,
            Session {
                session: id(203),
                ..s
            },
        ),
        (
            p,
            Session {
                launch: id(204),
                ..s
            },
        ),
    ] {
        let mut host = Supervisor {
            peer: Probe::Connected(observed, offered, ()),
            ..Default::default()
        };
        let recovery = reopen_when_free(f.dirs.stores(), launch(), None, &mut host).unwrap();
        assert_eq!(recovery.status(), &Status::Unknown(Gap::Identity));
        assert_eq!(host.confirmations, 0);
    }
}

#[test]
fn a_changed_peer_at_the_attachment_boundary_is_rejected() {
    let f = Fixture::new();
    drop(f.bound());
    let mut host = Supervisor {
        confirmation: Some((process(43), session())),
        ..Default::default()
    };
    let recovery = reopen_when_free(f.dirs.stores(), launch(), None, &mut host).unwrap();
    assert_eq!(recovery.status(), &Status::Unknown(Gap::Identity));
    assert_eq!(host.confirmations, 1);
}

#[test]
fn only_positive_exit_evidence_for_this_process_establishes_interruption() {
    let f = Fixture::new();
    drop(f.bound());
    for (peer, status) in [
        (Probe::Exited(process(42)), Status::Interrupted),
        (Probe::Exited(process(41)), Status::Unknown(Gap::Identity)),
        (Probe::Unknown, Status::Unknown(Gap::Unavailable)),
    ] {
        let mut host = Supervisor {
            peer,
            ..Default::default()
        };
        let recovery = reopen_when_free(f.dirs.stores(), launch(), None, &mut host).unwrap();
        assert_eq!(recovery.status(), &status);
    }
}

#[test]
fn missing_negotiation_or_unsupported_resume_does_not_probe_or_restart() {
    let f = Fixture::new();
    drop(f.bound());
    for (resume, status) in [
        (Resume::Unsupported, Status::Unsupported),
        (Resume::Unknown, Status::Unknown(Gap::Negotiation)),
    ] {
        let mut host = Supervisor {
            permission: Some(Access { resume, ..access() }),
            ..Default::default()
        };
        let recovery = reopen_when_free(f.dirs.stores(), launch(), None, &mut host).unwrap();
        assert_eq!(recovery.status(), &status);
        assert_eq!(host.probes, 0);
    }
}

#[test]
fn withdrawal_after_wait_prevents_confirmation() {
    let f = Fixture::new();
    drop(f.bound());
    let mut host = Supervisor {
        after_probe: Some(Box::new(|h| h.permission = None)),
        ..Default::default()
    };
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut host),
        Err(Error::Denied)
    ));
    assert_eq!(host.confirmations, 0);
}

#[test]
fn changed_ownership_even_with_new_permission_fences_the_channel() {
    let f = Fixture::new();
    drop(f.bound());
    let mut host = Supervisor {
        after_confirm: Some(Box::new(|h| {
            h.permission = Some(Access {
                epoch: 2.try_into().unwrap(),
                ..access()
            })
        })),
        ..Default::default()
    };
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut host),
        Err(Error::Stale)
    ));
}

#[test]
fn late_loss_of_resume_support_does_not_release_the_channel() {
    let f = Fixture::new();
    drop(f.bound());
    let mut host = Supervisor {
        after_confirm: Some(Box::new(|h| {
            h.permission = Some(Access {
                resume: Resume::Unsupported,
                ..access()
            })
        })),
        ..Default::default()
    };
    let recovery = reopen_when_free(f.dirs.stores(), launch(), None, &mut host).unwrap();
    assert_eq!(recovery.status(), &Status::Unsupported);
}

#[test]
fn denied_reader_cannot_even_probe_a_missing_checkpoint() {
    let f = Fixture::new();
    let mut host = Supervisor {
        permission: None,
        ..Default::default()
    };
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut host),
        Err(Error::Denied)
    ));
    assert_eq!(host.probes, 0);
}

#[test]
fn concurrent_recovery_cannot_share_a_writer_or_live_attachment() {
    let f = Fixture::new();
    let writer = f.bound();
    let mut other = Supervisor::default();
    let stores = f.dirs.stores();
    assert!(matches!(
        mythic_recovery::recover(stores, launch(), None, &mut other),
        Err(Error::Busy)
    ));
    drop(writer);
    let owner = reopen_when_free(stores, launch(), None, &mut Supervisor::default()).unwrap();
    assert_eq!(owner.status(), &Status::Live(()));
    thread::scope(|s| {
        s.spawn(|| {
            assert!(matches!(
                mythic_recovery::recover(stores, launch(), None, &mut other),
                Err(Error::Busy)
            ))
        })
        .join()
        .unwrap();
    });
    assert_eq!(other.probes, 0);
    drop(owner);
    let next = reopen_when_free(stores, launch(), None, &mut other).unwrap();
    assert_eq!(next.status(), &Status::Live(()));
}

#[test]
fn duplicate_pending_command_cannot_overwrite_the_original_intent() {
    let f = Fixture::new();
    let pending = f.bound().pending(id(20)).unwrap();
    assert!(matches!(pending.pending(id(20)), Err(Error::Invalid)));
    let recovery =
        reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()).unwrap();
    assert_eq!(recovery.record.effect, Effect::Pending(id(20)));
    assert_eq!(recovery.status(), &Status::Unknown(Gap::Effect));
}

#[test]
fn unrelated_confirmation_and_terminal_state_cannot_resolve_a_pending_effect() {
    for wrong_id in [false, true] {
        let f = Fixture::new();
        let pending = f.bound().pending(id(20)).unwrap();
        let result = if wrong_id {
            pending.confirm(id(21), Outcome::Succeeded).map(drop)
        } else {
            pending.end(End::Finished)
        };
        assert_eq!(result, Err(Error::Invalid));
    }
}

#[test]
fn ordered_whole_checkpoints_do_not_promote_provider_claims() {
    let f = Fixture::new();
    let writer = f
        .bound()
        .observe(&claim(1), || true)
        .unwrap()
        .observe(&claim(2), || true)
        .unwrap();
    let mut unrelated = claim(3);
    unrelated.operation.revision += 1;
    assert!(matches!(
        writer.observe(&unrelated, || true),
        Err(Error::Stale)
    ));
    let mut host = Supervisor {
        peer: Probe::Unknown,
        ..Default::default()
    };
    let recovery = reopen_when_free(f.dirs.stores(), launch(), None, &mut host).unwrap();
    assert_eq!(recovery.status(), &Status::Unknown(Gap::Unavailable));
    assert_eq!(recovery.verification.covered, 2);
    let anchor = recovery.record.checkpoint;
    drop(recovery);
    let mut history =
        wait_for_lock(|| mythic_audit::History::open(f.dirs.stores().audit).map_err(Error::from))
            .unwrap();
    assert_eq!(
        history.export(anchor, 0..2).unwrap().entries(),
        [claim(1), claim(2)]
    );
}

#[test]
fn audit_truncation_and_substitution_fence_an_otherwise_finished_launch() {
    let f = Fixture::new();
    f.bound()
        .observe(&claim(1), || true)
        .unwrap()
        .end(End::Finished)
        .unwrap();
    let path = f.dir.path().join("audit/history");
    let mut bytes = fs::read(&path).unwrap();
    bytes[50] ^= 1;
    for (copy, integrity) in [
        (&bytes[..], Integrity::Mismatch),
        (&bytes[..64], Integrity::Truncated),
    ] {
        fs::write(&path, copy).unwrap();
        let recovery =
            reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()).unwrap();
        assert_eq!(recovery.status(), &Status::Unknown(Gap::Audit));
        assert_eq!(recovery.verification.integrity, integrity);
        assert_eq!(fs::read(&path).unwrap(), copy);
    }
}

#[test]
fn partial_replayed_or_injected_frames_cannot_restore_a_terminal_claim() {
    let f = Fixture::new();
    let writer = f.bound();
    let path = f.dir.path().join("records/restart");
    let old = fs::read(&path).unwrap();
    writer.end(End::Interrupted).unwrap();
    let bytes = fs::read(&path).unwrap();
    let mut altered = bytes.clone();
    altered[9] ^= 1;
    let canary = b"touch PRIVATE-COMMAND";
    for copy in [
        Vec::new(),
        old,
        altered,
        bytes[..bytes.len() - 1].to_vec(),
        [&bytes[..], &bytes].concat(),
        [&bytes[..], canary].concat(),
    ] {
        fs::write(&path, &copy).unwrap();
        let error = reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default())
            .err()
            .unwrap();
        assert_eq!(error, Error::Corrupt);
        assert!(!format!("{error} {error:?}").contains("PRIVATE"));
        assert_eq!(fs::read(&path).unwrap(), copy);
    }
    assert!(!f.dir.path().join("PRIVATE-COMMAND").exists());
}

#[test]
fn partial_or_stale_holder_blocks_success() {
    let f = Fixture::new();
    f.bound().end(End::Finished).unwrap();
    let path = f.dir.path().join("holder/pins");
    let bytes = fs::read(&path).unwrap();
    for missing in [1, 32, bytes.len()] {
        fs::write(&path, &bytes[..bytes.len() - missing]).unwrap();
        assert!(matches!(
            reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()),
            Err(Error::Corrupt)
        ));
    }
}

#[test]
fn oversized_journal_is_rejected_before_decoding() {
    let f = Fixture::new();
    drop(f.bound());
    let file = OpenOptions::new()
        .write(true)
        .open(f.dir.path().join("records/restart"))
        .unwrap();
    file.set_len(524_289).unwrap();
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()),
        Err(Error::Limit)
    ));
}

#[test]
fn aliasing_private_directories_and_permissive_files_are_rejected() {
    let f = Fixture::new();
    drop(f.bound());
    let mut stores = f.dirs.stores();
    stores.holder = stores.records;
    assert!(matches!(
        reopen_when_free(stores, launch(), None, &mut Supervisor::default()),
        Err(Error::Unsafe)
    ));
    fs::set_permissions(
        f.dir.path().join("holder/pins"),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()),
        Err(Error::Unsafe)
    ));
}

#[test]
fn hard_links_and_swapped_symlinks_do_not_redirect_recovery() {
    let f = Fixture::new();
    drop(f.bound());
    let root = f.dir.path();
    let path = root.join("records/restart");
    let alias = root.join("copy");
    fs::hard_link(&path, &alias).unwrap();
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()),
        Err(Error::Unsafe)
    ));
    fs::remove_file(&alias).unwrap();
    let user = root.join("user");
    fs::write(&user, b"unrelated").unwrap();
    let mut host = Supervisor {
        after_probe: Some(Box::new(move |_| {
            fs::rename(&path, alias).unwrap();
            symlink(user, path).unwrap();
        })),
        ..Default::default()
    };
    assert!(reopen_when_free(f.dirs.stores(), launch(), None, &mut host).is_err());
    assert_eq!(host.confirmations, 0);
    assert_eq!(fs::read(root.join("user")).unwrap(), b"unrelated");
}

#[test]
fn swapped_holder_stops_retention_without_writing_through_a_link() {
    let f = Fixture::new();
    let root = f.dir.path();
    let path = root.join("holder/pins");
    let unrelated = root.join("other");
    fs::write(&unrelated, b"owner").unwrap();
    let writer = f.bound();
    let result = writer.observe(&claim(1), || {
        fs::rename(&path, root.join("old")).unwrap();
        symlink(&unrelated, &path).unwrap();
        true
    });
    assert!(result.is_err());
    assert_eq!(fs::read(unrelated).unwrap(), b"owner");
}

// Only fixed Git plumbing on disposable repositories and IDs captured directly
// from the trusted publisher. No recovery record supplies a subprocess argument.
fn git(root: &Path, args: &[&str]) -> String {
    let mut child = Helper(
        Command::new("/usr/bin/git")
            .current_dir(root)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_ALLOW_PROTOCOL", "")
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let start = Instant::now();
    while child.0.try_wait().unwrap().is_none() {
        assert!(start.elapsed() < LIMIT, "git timeout");
        thread::sleep(TICK);
    }
    assert!(child.0.wait().unwrap().success(), "{args:?}");
    let mut text = String::new();
    child
        .0
        .stdout
        .take()
        .unwrap()
        .take(8193)
        .read_to_string(&mut text)
        .unwrap();
    assert!(text.len() <= 8192);
    text.trim_end().to_owned()
}

fn rev(value: &str) -> Revision {
    value.try_into().unwrap()
}

fn chain(repo: &Path) -> Vec<Revision> {
    git(
        repo,
        &[
            "rev-list",
            "--first-parent",
            "--max-count=32",
            "refs/heads/main",
        ],
    )
    .lines()
    .map(rev)
    .collect()
}

fn message(repo: &Path, commit: &str) -> (mythic_workspace::Job, serde_json::Value) {
    let json: serde_json::Value =
        serde_json::from_str(&git(repo, &["show", "-s", "--format=%B", commit])).unwrap();
    let job = mythic_workspace::Job {
        binding: mythic_runtime::Binding {
            task: mythic_runtime::TaskId(serde_json::from_value(json["task"].clone()).unwrap()),
            actor: serde_json::from_value(json["actor"].clone()).unwrap(),
            contract: serde_json::from_value(json["contract"].clone()).unwrap(),
            intent: serde_json::from_value(json["intent"].clone()).unwrap(),
        },
        operation: serde_json::from_value(json["operation"].clone()).unwrap(),
    };
    (job, json)
}

fn inspect<'a>(repo: &Path, history: &'a [Revision], result: Option<&str>) -> Target<'a> {
    let task = "refs/heads/task-1";
    let (candidate_job, note) = message(repo, task);
    let candidate_parent = rev(&git(repo, &["show", "-s", "--format=%P", task]));
    assert_eq!(note["base"], candidate_parent.to_string());
    let integration = result.map(|commit| {
        let (job, note) = message(repo, commit);
        let parents = git(repo, &["show", "-s", "--format=%P", commit]);
        Integration {
            job,
            result: rev(&git(repo, &["rev-parse", commit])),
            inputs: Revisions {
                base: rev(note["base"].as_str().unwrap()),
                candidate: rev(note["candidate"].as_str().unwrap()),
                target: rev(note["target"].as_str().unwrap()),
            },
            parents: parents
                .split_whitespace()
                .map(rev)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap(),
        }
    });
    Target {
        main: rev(&git(repo, &["rev-parse", "refs/heads/main"])),
        first_parents: history,
        task_ref: rev(&git(repo, &["rev-parse", task])),
        candidate_parent,
        candidate_job,
        integration,
    }
}

fn retained<'a>(
    dirs: &'a Directories,
    project: &mut Project,
) -> (mythic_recovery::Recorder<'a>, mythic_workspace::Inputs) {
    let base = project.target().unwrap().clone();
    let job = launch().job;
    let task = project.allocate(job, &base, |_| true).unwrap();
    let writer = dirs
        .start(&base)
        .bind(process(42), session())
        .unwrap()
        .pending(id(11))
        .unwrap();
    fs::write(task.join("change"), b"candidate").unwrap();
    let writer = writer.confirm(id(11), Outcome::Succeeded).unwrap();
    project.retain(job, |_| true).unwrap();
    let inputs = project.inputs(job).unwrap();
    (writer.retain(&inputs).unwrap(), inputs)
}

#[test]
fn interrupted_job_keeps_the_exact_candidate_and_operation() {
    let temp = tempfile::tempdir().unwrap();
    let dirs = Directories::create(temp.path());
    let mut p = project(temp.path());
    let (writer, inputs) = retained(&dirs, &mut p);
    writer.end(End::Interrupted).unwrap();
    let history = chain(p.history());
    let target = inspect(p.history(), &history, None);
    let recovery = reopen_when_free(
        dirs.stores(),
        launch(),
        Some(&target),
        &mut Supervisor::default(),
    )
    .unwrap();
    assert_eq!(recovery.status(), &Status::Interrupted);
    assert_eq!(recovery.record.inputs, Some((&inputs).try_into().unwrap()));
    assert_eq!(recovery.record.launch, launch());
    assert_eq!(recovery.publication, Publication::Retained);
}

#[test]
fn finished_publication_survives_later_main_and_preserves_unrelated_dirty_work() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let dirs = Directories::create(root);
    let mut p = project(root);
    let (writer, inputs) = retained(&dirs, &mut p);
    let mut owner = Some(writer);
    let receipt = p
        .integrate(launch().job, &inputs, |effect| {
            if let WorkspaceEffect::Publish {
                result: Some(result),
                inputs,
                ..
            } = effect
            {
                owner = Some(owner.take().unwrap().publishing(inputs, result).unwrap());
            }
            true
        })
        .unwrap();
    owner
        .unwrap()
        .published(&receipt)
        .unwrap()
        .end(End::Finished)
        .unwrap();

    let mut second = launch().job;
    second.binding.task.0 = id(80);
    second.operation.id = id(81);
    let path = p.allocate(second, &receipt.result, |_| true).unwrap();
    fs::write(path.join("later"), b"new").unwrap();
    p.retain(second, |_| true).unwrap();
    p.integrate(second, &p.inputs(second).unwrap(), |_| true)
        .unwrap();
    fs::write(path.join("later"), b"still editing").unwrap();

    let dirty = root.join("unrelated");
    fs::create_dir(&dirty).unwrap();
    git(
        &dirty,
        &["init", "-q", "--template=", "--initial-branch=main"],
    );
    fs::write(dirty.join("notes"), b"staged").unwrap();
    git(&dirty, &["add", "--", "notes"]);
    fs::write(dirty.join("notes"), b"unsaved").unwrap();
    let index = fs::read(dirty.join(".git/index")).unwrap();
    let repo = p.history();
    let refs = git(repo, &["show-ref"]);
    let history = chain(repo);
    let mut target = inspect(repo, &history, Some("refs/heads/main^1"));
    drop(p);
    {
        let recovery = reopen_when_free(
            dirs.stores(),
            launch(),
            Some(&target),
            &mut Supervisor::default(),
        )
        .unwrap();
        assert_eq!(recovery.status(), &Status::Finished);
        assert_eq!(recovery.publication, Publication::Confirmed);
        assert_eq!(recovery.record.launch.job, receipt.job);
        assert_eq!(recovery.record.base.to_string(), inputs.base.id());
        assert_eq!(
            recovery.record.inputs,
            Some((&receipt.inputs).try_into().unwrap())
        );
        assert_eq!(
            recovery.record.result.unwrap().to_string(),
            receipt.result.id()
        );
        assert_eq!(
            recovery.record.effect,
            Effect::Confirmed(id(11), Outcome::Succeeded)
        );
    }

    let check_unknown = |target: &Target<'_>| {
        let recovery = reopen_when_free(
            dirs.stores(),
            launch(),
            Some(target),
            &mut Supervisor::default(),
        )
        .unwrap();
        assert_eq!(recovery.status(), &Status::Unknown(Gap::Publication));
        assert_eq!(recovery.publication, Publication::Unknown);
    };
    target.integration.as_mut().unwrap().parents.swap(0, 1);
    check_unknown(&target);
    target.integration.as_mut().unwrap().parents.swap(0, 1);
    target.integration.as_mut().unwrap().job.operation.revision += 1;
    check_unknown(&target);
    target.integration.as_mut().unwrap().job.operation.revision -= 1;
    target.task_ref = target.main;
    check_unknown(&target);
    assert_eq!(fs::read(path.join("later")).unwrap(), b"still editing");
    assert_eq!(fs::read(dirty.join("notes")).unwrap(), b"unsaved");
    assert_eq!(fs::read(dirty.join(".git/index")).unwrap(), index);
    assert_eq!(git(&root.join("managed/history.git"), &["show-ref"]), refs);
}

#[test]
fn loose_result_is_not_publication_and_reachable_result_cannot_invent_a_receipt() {
    for obstruct in [true, false] {
        let temp = tempfile::tempdir().unwrap();
        let dirs = Directories::create(temp.path());
        let mut p = project(temp.path());
        let (writer, inputs) = retained(&dirs, &mut p);
        let mut owner = Some(writer);
        let mut proposed = None;
        let repo = p.history().to_owned();
        let lock = repo.join("refs/heads/main.lock");
        let outcome = p.integrate(launch().job, &inputs, |effect| {
            if let WorkspaceEffect::Publish {
                result: Some(result),
                inputs,
                ..
            } = effect
            {
                owner = Some(owner.take().unwrap().publishing(inputs, result).unwrap());
                proposed = Some(result.clone());
                if obstruct {
                    fs::write(&lock, b"other publisher").unwrap();
                }
            }
            true
        });
        if obstruct {
            assert_eq!(outcome, Err(mythic_workspace::Error::Uncertain));
        } else {
            assert!(outcome.is_ok());
        }
        drop(owner);
        drop(p);
        let result = proposed.unwrap();
        let history = chain(&repo);
        let target = inspect(&repo, &history, Some(result.id()));
        let refs = git(&repo, &["show-ref"]);
        let recovery = reopen_when_free(
            dirs.stores(),
            launch(),
            Some(&target),
            &mut Supervisor::default(),
        )
        .unwrap();
        assert_eq!(recovery.status(), &Status::Unknown(Gap::Publication));
        assert_eq!(recovery.record.result.unwrap().to_string(), result.id());
        assert!(!recovery.record.receipt_retained);
        if obstruct {
            assert_eq!(recovery.publication, Publication::Unknown);
            assert_eq!(fs::read(lock).unwrap(), b"other publisher");
            assert_eq!(target.main.to_string(), inputs.target.id());
        } else {
            assert_eq!(recovery.publication, Publication::Observed);
        }
        assert_eq!(refs, git(&repo, &["show-ref"]));
    }
}

#[test]
fn audit_changed_while_waiting_for_the_peer_stops_attachment() {
    let f = Fixture::new();
    drop(f.bound());
    let path = f.dir.path().join("audit/history");
    let mut host = Supervisor {
        after_probe: Some(Box::new(move |_| {
            OpenOptions::new()
                .append(true)
                .open(path)
                .unwrap()
                .write_all(b"torn")
                .unwrap();
        })),
        ..Default::default()
    };
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut host),
        Err(Error::Changed)
    ));
    assert_eq!(host.confirmations, 0);
}

#[test]
fn lost_custody_after_append_preserves_the_unanchored_frame() {
    let f = Fixture::new();
    let result = f.bound().observe(&claim(1), || false);
    assert!(matches!(result, Err(Error::Denied)));
    let recovery =
        reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()).unwrap();
    assert_eq!(recovery.status(), &Status::Unknown(Gap::Audit));
    assert_eq!(recovery.verification.integrity, Integrity::VerifiedPrefix);
    assert_eq!(recovery.verification.covered, 0);
}

#[test]
fn exhausted_journal_does_not_append_an_unretainable_audit_event() {
    let f = Fixture::new();
    let mut writer = f.bound();
    for n in 1..=254 {
        writer = writer.observe(&claim(n), || true).unwrap();
    }
    assert!(matches!(
        writer.observe(&claim(255), || true),
        Err(Error::Limit)
    ));
    let recovery =
        reopen_when_free(f.dirs.stores(), launch(), None, &mut Supervisor::default()).unwrap();
    assert_eq!(recovery.verification.integrity, Integrity::Verified);
    assert_eq!(recovery.verification.covered, 254);
}

#[test]
fn creation_cannot_reset_an_existing_pending_effect() {
    let f = Fixture::new();
    drop(f.bound().pending(id(11)).unwrap());
    let stores = f.dirs.stores();
    let recovery = reopen_when_free(stores, launch(), None, &mut Supervisor::default()).unwrap();
    let genesis = recovery.record.checkpoint;
    drop(recovery);
    let result =
        wait_for_lock(|| mythic_recovery::Recorder::create(stores, launch(), &f.base, genesis));
    assert!(matches!(
        result,
        Err(Error::Io(std::io::ErrorKind::AlreadyExists))
    ));
    let recovery = reopen_when_free(stores, launch(), None, &mut Supervisor::default()).unwrap();
    assert_eq!(recovery.record.effect, Effect::Pending(id(11)));
}

#[test]
fn same_length_corruption_before_dispatch_fences_the_writer() {
    let f = Fixture::new();
    let writer = f.bound();
    let path = f.dir.path().join("records/restart");
    let mut bytes = fs::read(&path).unwrap();
    bytes[1] ^= 1;
    fs::write(&path, &bytes).unwrap();
    assert!(matches!(writer.pending(id(11)), Err(Error::Corrupt)));
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[test]
fn audit_suffix_during_final_confirmation_blocks_attachment() {
    let f = Fixture::new();
    drop(f.bound());
    let path = f.dir.path().join("audit/history");
    let mut host = Supervisor {
        after_confirm: Some(Box::new(move |_| {
            OpenOptions::new()
                .append(true)
                .open(path)
                .unwrap()
                .write_all(b"torn")
                .unwrap();
        })),
        ..Default::default()
    };
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut host),
        Err(Error::Changed)
    ));
    assert_eq!(host.confirmations, 1);
}

#[test]
fn same_length_journal_edit_during_final_confirmation_blocks_attachment() {
    let f = Fixture::new();
    drop(f.bound());
    let path = f.dir.path().join("records/restart");
    let mut host = Supervisor {
        after_confirm: Some(Box::new(move |_| {
            let mut bytes = fs::read(&path).unwrap();
            bytes[1] ^= 1;
            fs::write(path, bytes).unwrap();
        })),
        ..Default::default()
    };
    assert!(matches!(
        reopen_when_free(f.dirs.stores(), launch(), None, &mut host),
        Err(Error::Corrupt)
    ));
    assert_eq!(host.confirmations, 1);
}
