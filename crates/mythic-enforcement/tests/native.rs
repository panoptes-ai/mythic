// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use std::fs;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::fs::symlink;

use mythic_enforcement::{
    Adoption, Class, Denial, Effect, Exchange, MarkerTest, Outcome, Policy, Reference, Scope,
    VerifiedHelper,
};
use sha2::{Digest, Sha256};

const OPERATION: Reference = Reference {
    id: 0x4000_8000_0000_0000_0001,
    revision: 3,
};
const AUTHORITY: Reference = Reference {
    id: 0x4000_8000_0000_0000_0002,
    revision: 1,
};
const EXCHANGE: Exchange<'static> = Exchange {
    operation: OPERATION,
    authority: AUTHORITY,
    requested: Effect::Modify,
    offered: Effect::Modify,
    required: &["offline"],
    guaranteed: &["offline"],
};
const POLICY: Policy = Policy {
    revision: 7,
    adoption: Adoption::Current {
        authority: AUTHORITY,
        effect: Effect::Modify,
        scope: Scope::MARKER,
    },
    user: Some(Scope::MARKER),
    project: Some(Scope::MARKER),
    task: Some(Scope::MARKER),
};

fn verify() -> VerifiedHelper {
    // CI runners can leave inheritable handles in the test process. Keep
    // them out of the bootstrap. The helper still rejects any that survive.
    close_fds::set_fds_cloexec_threadsafe(3, &[]);
    // The pin comes from the trusted Cargo build, before runtime lookup.
    let mut pin = Sha256::new();
    std::io::copy(
        &mut fs::File::open(env!("CARGO_BIN_EXE_mythic-marker")).unwrap(),
        &mut pin,
    )
    .unwrap();
    let pin = pin.finalize();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    VerifiedHelper::verify(
        fs::File::open(env!("CARGO_BIN_EXE_mythic-marker")).unwrap(),
        pin.into(),
        listener,
    )
    .unwrap()
}

fn queued(helper: &VerifiedHelper) -> MarkerTest<'_> {
    MarkerTest::queue(EXCHANGE, POLICY, Some(helper)).unwrap()
}

#[test]
fn offline_helper_reaps_before_one_brokered_write() {
    let helper = verify();
    let mut job = MarkerTest::queue(EXCHANGE, POLICY, Some(&helper)).unwrap();
    let target = job.target();
    let launch = job.launch(&POLICY);
    assert_eq!(launch.outcome, Outcome::Allowed);
    assert_eq!(launch.class(), Class::Enforced);
    assert_eq!(launch.scope, Scope::MARKER);
    assert_eq!(fs::read(&target).unwrap(), b"");
    assert_eq!(job.commit(&POLICY).outcome, Outcome::Allowed);
    assert_eq!(job.commit(&POLICY).outcome, Outcome::Denied(Denial::Stale));
    assert_eq!(fs::read(&target).unwrap(), b"1");
    assert_eq!(fs::read(helper.canary()).unwrap(), b"untouched");
    helper.listener().set_nonblocking(true).unwrap();
    assert_eq!(
        helper.listener().accept().unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    drop(job);
    assert!(!target.try_exists().unwrap());
}

#[test]
fn missing_control_never_dispatches() {
    let mut job = MarkerTest::queue(EXCHANGE, POLICY, None).unwrap();
    let decision = job.launch(&POLICY);
    assert_eq!(decision.outcome, Outcome::InsufficientEnforcement);
    assert_eq!(decision.class(), Class::Unproven);
    assert_eq!(decision.scope, Scope::EMPTY);
    assert_eq!(fs::read(job.target()).unwrap(), b"");
}

#[test]
fn wrong_build_cannot_establish_a_profile() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    assert!(matches!(
        VerifiedHelper::verify(
            fs::File::open(env!("CARGO_BIN_EXE_mythic-marker")).unwrap(),
            [0; 32],
            listener
        ),
        Err(Outcome::InsufficientEnforcement)
    ));
}

#[test]
fn queued_project_change_spends_the_approval() {
    let helper = verify();
    let mut job = queued(&helper);
    assert_eq!(job.preview().outcome, Outcome::Allowed);
    let changed = Policy {
        revision: 8,
        project: Some(Scope::EMPTY),
        ..POLICY
    };
    let denial = job.launch(&changed);
    assert_eq!(denial.operation, OPERATION);
    assert_eq!(denial.policy_revision, 8);
    assert_eq!(denial.outcome, Outcome::Denied(Denial::OutsideProject));
    assert_eq!(denial.scope, Scope::EMPTY);
    assert_eq!(job.launch(&POLICY).outcome, Outcome::Denied(Denial::Stale));
    assert_eq!(fs::read(job.target()).unwrap(), b"");
}

#[test]
fn changed_owner_requires_a_fresh_preview_even_with_equal_permissions() {
    let helper = verify();
    let mut job = queued(&helper);
    let changed = Policy {
        revision: 8,
        ..POLICY
    };
    assert_eq!(job.launch(&changed).outcome, Outcome::Denied(Denial::Stale));
}

#[test]
fn revocation_after_exit_fences_the_marker() {
    let helper = verify();
    let mut job = queued(&helper);
    assert_eq!(job.launch(&POLICY).outcome, Outcome::Allowed);
    let revoked = Policy {
        adoption: Adoption::Revoked,
        ..POLICY
    };
    assert_eq!(
        job.commit(&revoked).outcome,
        Outcome::Denied(Denial::Revoked)
    );
    assert_eq!(fs::read(job.target()).unwrap(), b"");
}

#[test]
fn replacement_at_launch_barrier_blocks_the_original_approval() {
    let helper = verify();
    let mut job = queued(&helper);
    assert_eq!(job.preview().outcome, Outcome::Allowed);
    let target = job.target();
    let original = target.with_extension("original");
    fs::rename(&target, &original).unwrap();
    fs::write(&target, b"").unwrap();
    assert_eq!(
        job.launch(&POLICY).outcome,
        Outcome::Denied(Denial::UnsafeTarget)
    );
    assert_eq!(fs::read(target).unwrap(), b"");
    assert_eq!(fs::read(original).unwrap(), b"");
}

#[test]
fn symlink_to_the_same_object_is_rejected_after_exit() {
    let helper = verify();
    let mut job = queued(&helper);
    assert_eq!(job.launch(&POLICY).outcome, Outcome::Allowed);
    let target = job.target();
    let original = target.with_extension("original");
    fs::rename(&target, &original).unwrap();
    symlink(&original, &target).unwrap();
    let denial = job.commit(&POLICY);
    assert_eq!(denial.outcome, Outcome::Denied(Denial::UnsafeTarget));
    assert_eq!(denial.scope, Scope::EMPTY);
    assert!(!format!("{denial:?}").contains("original"));
    assert_eq!(fs::read(original).unwrap(), b"");
}

#[test]
fn hard_link_blocks_dispatch() {
    let helper = verify();
    let mut job = queued(&helper);
    let target = job.target();
    fs::hard_link(&target, target.with_extension("alias")).unwrap();
    assert_eq!(
        job.launch(&POLICY).outcome,
        Outcome::Denied(Denial::UnsafeTarget)
    );
}

#[test]
fn substituted_helper_never_runs() {
    let helper = verify();
    let mut job = queued(&helper);
    assert_eq!(job.preview().outcome, Outcome::Allowed);
    let image = helper.canary().with_file_name("mythic-marker");
    let original = image.with_extension("original");
    fs::rename(&image, &original).unwrap();
    symlink(original, image).unwrap();
    assert_eq!(
        job.launch(&POLICY).outcome,
        Outcome::Denied(Denial::UnsafeTarget)
    );
    assert_eq!(fs::read(job.target()).unwrap(), b"");
}

#[test]
fn directory_symlink_cannot_rebind_the_original_target() {
    let helper = verify();
    let mut job = queued(&helper);
    let target = job.target();
    let directory = target.parent().unwrap();
    let scratch = tempfile::tempdir_in(directory.parent().unwrap()).unwrap();
    let moved = scratch.path().join("moved");
    fs::rename(directory, &moved).unwrap();
    symlink(&moved, directory).unwrap();
    assert_eq!(
        job.launch(&POLICY).outcome,
        Outcome::Denied(Denial::UnsafeTarget)
    );
    assert_eq!(fs::read(target).unwrap(), b"");
}

#[test]
fn commit_requires_confirmed_termination() {
    let helper = verify();
    let mut job = queued(&helper);
    assert_eq!(job.commit(&POLICY).outcome, Outcome::Denied(Denial::Stale));
    assert_eq!(job.launch(&POLICY).outcome, Outcome::Denied(Denial::Stale));
    assert_eq!(fs::read(job.target()).unwrap(), b"");
}
