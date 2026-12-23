// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

use mythic_audit::{Id, Reference};
use mythic_cancellation::{
    Action, Error, Escalation, Launch, Removal, Reply, Request, Scenario, Tree,
};
use mythic_runtime::{Binding, TaskId};
use mythic_workspace::{Blob, Error as WorkspaceError, Files, Job, Project};
use rustix::{
    io::Errno,
    process::{Pid, Signal, WaitId, WaitIdOptions, getpgid, getsid, waitid},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    os::unix::process::ExitStatusExt,
    path::PathBuf,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

const HELPER: &str = env!("CARGO_BIN_EXE_mythic-stop-fixture");
const NOTE: &[u8] = include_bytes!("../fixtures/note.txt");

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

fn project() -> (TempDir, Project, PathBuf) {
    // CI can pass inheritable descriptors to the test host. Fence them before
    // starting Git or the fixture. Both helpers still reject any that survive.
    close_fds::set_fds_cloexec_threadsafe(3, &[]);
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("managed");
    let files = Files::from([(
        "note".into(),
        Blob {
            bytes: Arc::from(NOTE),
            executable: false,
        },
    )]);
    let mut project = Project::create(&root, files).unwrap();
    let base = project.target().unwrap().clone();
    let path = project.allocate(job(1), &base, |_| true).unwrap();
    (tmp, project, path)
}

fn pin() -> [u8; 32] {
    Sha256::digest(fs::read(HELPER).unwrap()).into()
}

fn launch(
    project: &Project,
    job: Job,
    mode: Scenario,
    digest: [u8; 32],
    admit: impl FnMut(Launch) -> bool,
) -> Result<Tree, Error> {
    // On macOS another test can spawn between socketpair and setting
    // close-on-exec. Serialize fixture setup only. Live trees still overlap.
    #[cfg(target_os = "macos")]
    let _guard = {
        static SETUP: std::sync::Mutex<()> = std::sync::Mutex::new(());
        SETUP.lock().unwrap()
    };
    Tree::launch(
        project,
        job,
        File::open(HELPER).unwrap(),
        digest,
        mode,
        admit,
    )
}

fn start(project: &Project, job: Job, mode: Scenario) -> Tree {
    launch(project, job, mode, pin(), |launch| launch.job == job).unwrap()
}

fn pids(tree: &Tree) -> [Pid; 2] {
    let (leader, leaf) = tree.fixture_pids();
    [leader, leaf].map(|p| Pid::from_raw(i32::try_from(p).unwrap()).unwrap())
}

fn exited(leader: Pid) -> bool {
    waitid(
        WaitId::Pid(leader),
        WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT,
    )
    .unwrap()
    .is_some()
}

fn await_parent_exit(leader: Pid) {
    let start = Instant::now();
    while !exited(leader) {
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "parent did not exit"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

fn running([leader, leaf]: [Pid; 2]) {
    assert!(!exited(leader));
    for pid in [leader, leaf] {
        assert_eq!(getsid(Some(pid)), Ok(leader));
        assert_eq!(getpgid(Some(pid)), Ok(leader));
    }
}

fn gone([leader, leaf]: [Pid; 2]) {
    for pid in [leader, leaf] {
        assert_eq!(getpgid(Some(pid)), Err(Errno::SRCH));
    }
    assert_eq!(
        waitid(
            WaitId::Pid(leader),
            WaitIdOptions::EXITED | WaitIdOptions::NOHANG
        )
        .unwrap_err(),
        Errno::CHILD
    );
}

#[test]
fn cooperative_stop_and_late_replay_leave_the_other_tree_running() {
    let (_tmp, mut project, path) = project();
    let base = project.target().unwrap().clone();
    let other = project.allocate(job(2), &base, |_| true).unwrap();
    let mut selected = start(&project, job(1), Scenario::Cooperate);
    let mut survivor = start(&project, job(2), Scenario::Cooperate);
    let launch = selected.evidence().launch;
    running(pids(&selected));
    running(pids(&survivor));
    selected
        .request(launch, |action| {
            assert!(matches!(action, Action::Request));
            Some(launch)
        })
        .unwrap();
    selected.request(launch, |_| panic!("duplicate")).unwrap();
    selected
        .finish(|_| panic!("unexpected escalation"))
        .unwrap();
    let result = selected.evidence();
    assert_eq!(result.request, Request::Sent);
    assert_eq!(result.reply, Reply::Acknowledged);
    assert!(result.reaped.unwrap().success());
    assert!(result.verified);
    gone(pids(&selected));
    assert!(path.exists());
    let mut checks = 0;
    selected
        .remove(&mut project, launch, &base, |action| {
            let Action::Remove {
                path: reviewed,
                retained,
            } = action
            else {
                panic!("expected a removal review");
            };
            assert_eq!(reviewed, path);
            assert_eq!(retained, &base);
            checks += 1;
            Some(launch)
        })
        .unwrap();
    assert_eq!(checks, 2);
    let receipt = selected.evidence().clone();
    assert_eq!(receipt.removal, Removal::Removed(base.clone()));
    selected
        .request(launch, |_| panic!("late request"))
        .unwrap();
    selected.finish(|_| panic!("repeated kill")).unwrap();
    selected
        .remove(&mut project, launch, &base, |_| panic!("repeated cleanup"))
        .unwrap();
    assert_eq!(&receipt, selected.evidence());
    assert!(!path.exists());
    assert_eq!(fs::read(other.join("note")).unwrap(), NOTE);
    running(pids(&survivor));
    let second = survivor.evidence().launch;
    survivor.request(second, |_| Some(second)).unwrap();
    survivor.finish(|_| panic!()).unwrap();
    gone(pids(&survivor));
}

#[test]
fn parent_acknowledgment_and_exit_do_not_hide_a_live_leaf() {
    let (_tmp, project, _) = project();
    let mut tree = start(&project, job(1), Scenario::ParentFirst);
    let launch = tree.evidence().launch;
    let [leader, leaf] = pids(&tree);
    tree.request(launch, |_| Some(launch)).unwrap();
    await_parent_exit(leader);
    let partial = tree.observe().unwrap();
    assert_eq!(partial.reply, Reply::Acknowledged);
    assert!(partial.parent_exited && partial.reaped.is_none() && !partial.verified);
    tree.finish(|action| {
        assert!(matches!(action, Action::Escalate));
        assert!(exited(leader));
        assert_eq!(getpgid(Some(leaf)), Ok(leader));
        Some(launch)
    })
    .unwrap();
    let result = tree.evidence();
    assert_eq!(result.reply, Reply::Acknowledged);
    assert_eq!(result.escalation, Escalation::Sent);
    assert!(result.reaped.unwrap().success());
    assert!(result.verified);
    gone([leader, leaf]);
}

#[test]
fn unresponsive_parent_and_leaf_require_forced_termination() {
    let (_tmp, mut project, _) = project();
    let base = project.target().unwrap().clone();
    project.allocate(job(2), &base, |_| true).unwrap();
    let survivor = start(&project, job(2), Scenario::Cooperate);
    let mut tree = start(&project, job(1), Scenario::Stall);
    let launch = tree.evidence().launch;
    let pair = pids(&tree);
    tree.request(launch, |_| Some(launch)).unwrap();
    tree.finish(|_| {
        running(pair);
        Some(launch)
    })
    .unwrap();
    assert_eq!(
        tree.evidence().reaped.unwrap().signal(),
        Some(Signal::KILL.as_raw())
    );
    gone(pair);
    tree.request(launch, |_| panic!("late request")).unwrap();
    tree.finish(|_| panic!("repeated signal")).unwrap();
    running(pids(&survivor));
}

#[test]
fn disconnect_and_grace_expiry_cannot_authorize_cleanup() {
    let (_tmp, mut project, path) = project();
    let base = project.target().unwrap().clone();
    let mut tree = start(&project, job(1), Scenario::Disconnect);
    let launch = tree.evidence().launch;
    let [leader, leaf] = pids(&tree);
    tree.request(launch, |_| Some(launch)).unwrap();
    await_parent_exit(leader);
    assert_eq!(
        tree.finish(|action| {
            assert!(matches!(action, Action::Escalate));
            None
        }),
        Err(Error::Denied)
    );
    let stopping = tree.evidence().clone();
    assert_eq!(stopping.request, Request::Sent);
    assert_eq!(stopping.reply, Reply::Disconnected);
    assert!(stopping.parent_exited);
    assert!(!stopping.verified);
    assert_eq!(stopping.escalation, Escalation::None);
    assert_eq!(getpgid(Some(leaf)), Ok(leader));
    assert_eq!(
        tree.remove(&mut project, launch, &base, |_| panic!("live tree")),
        Err(Error::Unverified)
    );
    assert!(path.exists());
    tree.request(launch, |_| panic!("must not resume")).unwrap();
    assert_eq!(tree.evidence(), &stopping);
    tree.finish(|_| Some(launch)).unwrap();
    assert_eq!(tree.evidence().reply, Reply::Disconnected);
    gone([leader, leaf]);
}

fn await_absence(pid: Pid) {
    let start = Instant::now();
    while getpgid(Some(pid)) != Err(Errno::SRCH) {
        assert!(start.elapsed() < Duration::from_secs(3), "fixture survived");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn losing_the_wait_handle_at_the_signal_barrier_fences_all_later_attempts() {
    let (_tmp, project, _) = project();
    let mut tree = start(&project, job(1), Scenario::ParentFirst);
    let launch = tree.evidence().launch;
    let [leader, leaf] = pids(&tree);
    tree.request(launch, |_| Some(launch)).unwrap();
    await_parent_exit(leader);
    assert_eq!(
        tree.finish(|_| {
            // Fault injection. A competing waiter steals only our exited fixture.
            let status = waitid(
                WaitId::Pid(leader),
                WaitIdOptions::EXITED | WaitIdOptions::NOHANG,
            )
            .unwrap()
            .unwrap();
            assert_eq!(status.exit_status(), Some(0));
            Some(launch)
        }),
        Err(Error::LostCustody)
    );
    assert_eq!(
        tree.finish(|_| panic!("lost custody")),
        Err(Error::LostCustody)
    );
    assert!(tree.evidence().parent_exited);
    assert_eq!(tree.evidence().escalation, Escalation::None);
    assert_eq!(getpgid(Some(leaf)), Ok(leader));
    drop(tree);
    await_absence(leaf);
}

#[test]
fn simulated_pid_reuse_for_the_same_job_does_not_retarget_a_stop() {
    let (_tmp, project, _) = project();
    let mut original = start(&project, job(1), Scenario::Stall);
    let first = original.evidence().launch;
    let mut replacement = start(&project, job(1), Scenario::Cooperate);
    let second = replacement.evidence().launch;
    assert_ne!(first, second);

    // Only the host's lookup is simulated. Both sessions are real, with
    // different OS identifiers. No numeric identifier is a signal input.
    let pid = original.fixture_pids().0;
    let mut registry = std::collections::HashMap::from([(pid, first)]);
    original
        .request(first, |_| registry.get(&pid).copied())
        .unwrap();
    assert_eq!(
        original.finish(|_| {
            registry.insert(pid, second);
            registry.get(&pid).copied()
        }),
        Err(Error::Stale)
    );
    assert_eq!(original.evidence().escalation, Escalation::None);
    assert_eq!(
        replacement.request(first, |_| panic!("replay")),
        Err(Error::Stale)
    );
    running(pids(&original));
    running(pids(&replacement));
    let pair = pids(&original);
    drop(original);
    await_absence(pair[1]);
    gone(pair);
    running(pids(&replacement));
    replacement.request(second, |_| Some(second)).unwrap();
    replacement.finish(|_| panic!()).unwrap();
}

#[test]
fn a_request_needs_the_complete_binding_operation_revision_and_current_authority() {
    let (_tmp, project, _) = project();
    let mut tree = start(&project, job(1), Scenario::Cooperate);
    let launch = tree.evidence().launch;
    let mut stale = [launch; 5];
    stale[0].job.binding.actor = job(2).binding.task.0;
    stale[1].job.binding.intent.revision += 1;
    stale[2].job.binding.contract.revision += 1;
    stale[3].job.binding.task = job(2).binding.task;
    stale[4].job.operation.revision += 1;
    for wrong in stale {
        assert_eq!(
            tree.request(wrong, |_| panic!("wrong target")),
            Err(Error::Stale)
        );
        assert_eq!(tree.request(launch, |_| Some(wrong)), Err(Error::Stale));
    }
    assert_eq!(tree.request(launch, |_| None), Err(Error::Denied));
    assert_eq!(tree.finish(|_| panic!()), Err(Error::NotRequested));
    assert_eq!(tree.evidence().request, Request::Pending);
    running(pids(&tree));
}

#[test]
fn an_unpinned_image_cannot_reach_admission() {
    let (_tmp, project, _) = project();
    assert!(matches!(
        launch(&project, job(1), Scenario::Cooperate, [0; 32], |_| panic!(
            "wrong pin"
        )),
        Err(Error::Unsupported)
    ));
}

#[test]
fn denial_at_launch_never_releases_a_tree() {
    let (_tmp, project, _) = project();
    assert!(matches!(
        launch(&project, job(1), Scenario::Stall, pin(), |_| false),
        Err(Error::Denied)
    ));
}

#[test]
fn withdrawal_on_the_second_remove_check_preserves_the_retained_candidate() {
    let (_tmp, mut project, path) = project();
    let mut tree = start(&project, job(1), Scenario::Cooperate);
    let launch = tree.evidence().launch;
    let base = project.target().unwrap().clone();
    let note = path.join("note");
    fs::write(&note, b"prior edit").unwrap();
    tree.request(launch, |_| Some(launch)).unwrap();
    tree.finish(|_| panic!()).unwrap();
    assert_eq!(fs::read(&note).unwrap(), b"prior edit");
    let retained = project.retain(job(1), |_| true).unwrap();
    assert_eq!(
        tree.remove(&mut project, launch, &base, |_| panic!("wrong disposition")),
        Err(Error::Cleanup(WorkspaceError::Denied))
    );
    let mut checks = 0;
    assert_eq!(
        tree.remove(&mut project, launch, &retained, |_| {
            checks += 1;
            (checks == 1).then_some(launch)
        }),
        Err(Error::Cleanup(WorkspaceError::Denied))
    );
    assert_eq!(checks, 2);
    assert_eq!(
        tree.evidence().removal,
        Removal::Interrupted { remaining: true }
    );
    assert_eq!(tree.remaining(&project), Some(path.as_path()));
    assert_eq!(fs::read(&note).unwrap(), b"prior edit");
    tree.remove(&mut project, launch, &retained, |_| Some(launch))
        .unwrap();
    assert_eq!(
        tree.remove(&mut project, launch, &base, |_| panic!(
            "conflicting replay"
        )),
        Err(Error::Stale)
    );
    assert!(tree.remaining(&project).is_none());
    assert!(!path.exists());
}

#[test]
fn interrupted_cleanup_keeps_a_late_user_edit_and_reports_remaining_custody() {
    let (_tmp, mut project, path) = project();
    let mut tree = start(&project, job(1), Scenario::Cooperate);
    let launch = tree.evidence().launch;
    let note = path.join("note");
    let extra = path.join("temporary");
    fs::write(&extra, b"fixture").unwrap();
    tree.request(launch, |_| Some(launch)).unwrap();
    tree.finish(|_| panic!()).unwrap();
    let retained = project.retain(job(1), |_| true).unwrap();
    let mut checks = 0;
    assert_eq!(
        tree.remove(&mut project, launch, &retained, |_| {
            checks += 1;
            if checks == 2 {
                // Simulate an interrupted remover and a concurrent edit between
                // review and use. Only the disposable fixture owns these bytes.
                fs::remove_file(&extra).unwrap();
                fs::write(&note, b"user edit").unwrap();
            }
            Some(launch)
        }),
        Err(Error::Cleanup(WorkspaceError::Stale))
    );
    assert_eq!(
        tree.evidence().removal,
        Removal::Interrupted { remaining: true }
    );
    assert_eq!(tree.remaining(&project), Some(path.as_path()));
    assert_eq!(fs::read(note).unwrap(), b"user edit");
    assert!(!extra.exists());
    assert!(tree.evidence().verified);
}

#[test]
fn a_previous_launch_cannot_remove_a_relaunched_workspace() {
    let (_tmp, mut project, path) = project();
    let base = project.target().unwrap().clone();
    let mut first = start(&project, job(1), Scenario::Cooperate);
    let original = first.evidence().launch;
    first.request(original, |_| Some(original)).unwrap();
    first.finish(|_| panic!()).unwrap();

    let second = start(&project, job(1), Scenario::Cooperate);
    let current = second.evidence().launch;
    assert_eq!(
        first.remove(&mut project, original, &base, |_| Some(current)),
        Err(Error::Cleanup(WorkspaceError::Denied))
    );
    assert_eq!(first.remaining(&project), Some(path.as_path()));
    running(pids(&second));
}
