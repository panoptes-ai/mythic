// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Real disposable files and independent in-memory checkpoint holders.
mod support;
use support::*;

use mythic_audit::{Checkpoint, History, Observation, Outcome};
use mythic_core::inspection::{Inspection, Support, Target};
use mythic_events::{Anchor, Error, MAX_READERS, Replay, Stop, Worker};
use mythic_runtime::{self as runtime, Command, Phase, Rejection, RetentionError, Status};
use mythic_scheduler::{self as scheduler, Budget};
use std::{
    fs::{self, File, Permissions},
    os::unix::fs::{PermissionsExt, symlink},
    thread,
};

struct Store {
    temp: tempfile::TempDir,
    directory: File,
    audit: Checkpoint,
    anchor: Option<Anchor>,
    history: History,
    fail_audit: Option<u32>,
    fail_stream: Option<u32>,
}
impl Store {
    fn new() -> Self {
        let temp = tempfile::Builder::new()
            .permissions(Permissions::from_mode(0o700))
            .tempdir()
            .unwrap();
        let directory = File::open(temp.path()).unwrap();
        let (history, audit) = History::create(&directory, id(15)).unwrap();
        Self {
            temp,
            directory,
            audit,
            history,
            anchor: None,
            fail_audit: None,
            fail_stream: None,
        }
    }
    fn worker(&mut self) -> Worker<'_> {
        Worker::create(
            &self.directory,
            &mut self.history,
            self.audit,
            budget(1),
            |audit| {
                if self.fail_audit == Some(audit.count()) {
                    return Err(RetentionError);
                }
                self.audit = audit;
                Ok(())
            },
            |anchor| {
                if self.fail_stream == Some(anchor.count()) {
                    return Err(RetentionError);
                }
                self.anchor = Some(anchor);
                Ok(())
            },
        )
        .unwrap()
    }
    fn reopen(&mut self) -> Result<Replay, Error> {
        Replay::open(&self.directory, &mut self.history, self.anchor)
    }
    fn path(&self) -> std::path::PathBuf {
        self.temp.path().join("events")
    }
    fn recorded() -> Self {
        let mut store = Self::new();
        let mut w = store.worker();
        submit(&mut w, 1).unwrap();
        send(&mut w, 1, 2, Command::Observe).unwrap();
        send(&mut w, 1, 3, Command::Evidence(reference(3))).unwrap();
        drop(w);
        store
    }
}
fn submit(w: &mut Worker<'_>, n: u32) -> Result<(), Error> {
    w.submit(
        &Simulation,
        ticket(n),
        stamp(n),
        request(n).as_bytes(),
        offer(n),
    )
}
fn send(w: &mut Worker<'_>, n: u32, seq: u32, command: Command) -> Result<Status, Error> {
    w.send(&Simulation, task(n), id(13), stamp(seq), command)
}

#[test]
fn held_inspection_keeps_its_revision_while_the_queue_drains() {
    let mut store = Store::new();
    let mut w = store.worker();
    let mut reader = w.subscribe().unwrap();
    submit(&mut w, 1).unwrap();
    let first = reader.recv().unwrap();
    let pinned = first.point(1).unwrap();
    let mut inspection = Inspection::new(Target {
        selection: pinned.task,
        evidence: pinned.record,
        revision: (first.history, first.cursor()),
    });
    let old = inspection.begin_lookup().unwrap();
    submit(&mut w, 2).unwrap();
    send(&mut w, 1, 3, Command::Observe).unwrap();
    send(&mut w, 1, 4, Command::Evidence(reference(3))).unwrap();
    assert_eq!(w.job(task(2)).unwrap().start_order, Some(2));
    assert_eq!(first.cursor(), 1);
    assert_eq!(first.point(2), None);
    let latest = reader.recv().unwrap();
    assert_eq!((latest.cursor(), latest.skipped), (4, 2));
    assert_eq!(
        latest.latest(task(1)).unwrap().status.phase,
        Phase::Completed
    );
    inspection.advance((latest.history, latest.cursor()), Support::Recorded);
    assert!(!inspection.finish_lookup(old, Support::Removed));
    assert_eq!(inspection.inspected().evidence, pinned.record);
    assert_eq!(latest.point(1), Some(pinned));
    assert_eq!(latest.point(0), None);
    drop(w);
    let replay = store.reopen().unwrap();
    for event in replay.events() {
        assert_eq!(latest.point(event.sequence), Some(event.into()));
    }
}

#[test]
fn disconnected_cancellation_keeps_the_reservation_and_the_rejected_claim() {
    let mut store = Store::new();
    let mut w = store.worker();
    submit(&mut w, 1).unwrap();
    submit(&mut w, 2).unwrap();
    send(&mut w, 1, 3, Command::Cancel).unwrap();
    send(&mut w, 1, 4, Command::Disconnect).unwrap();
    let late = Command::Evidence(reference(3));
    for _ in 0..2 {
        assert_eq!(
            send(&mut w, 1, 5, late),
            Err(Error::Scheduler(scheduler::Error::Runtime(
                runtime::Error::Rejected(Rejection::Disconnected)
            )))
        );
    }
    assert_eq!(w.metrics(&Simulation).reserved, 1);
    assert_eq!(w.metrics(&Simulation).queued, 1);
    assert_eq!(
        send(&mut w, 1, 5, Command::Fail),
        Err(Error::Scheduler(scheduler::Error::Runtime(
            runtime::Error::Conflict
        )))
    );
    drop(w);
    let replay = store.reopen().unwrap();
    assert_eq!(replay.events().len(), 4);
    let event = replay.events().last().unwrap();
    assert_eq!(event.rejection, Some(Rejection::Disconnected));
    assert_eq!(
        event.entry.observation,
        Observation::ProviderClaim(Outcome::Success)
    );
    assert_eq!(event.command, late);
    assert_eq!(event.policy_revision, 7);
    assert_eq!(event.status.outcome(), Outcome::Unknown);
    assert!(event.status.cancellation_pending());
}

#[test]
fn audit_failure_in_a_drain_preserves_the_preceding_terminal_event() {
    let mut store = Store::new();
    store.fail_audit = Some(3);
    let mut w = store.worker();
    let mut reader = w.subscribe().unwrap();
    submit(&mut w, 1).unwrap();
    submit(&mut w, 2).unwrap();
    assert_eq!(
        send(&mut w, 1, 3, Command::Fail),
        Err(Error::Scheduler(scheduler::Error::Runtime(
            runtime::Error::Retention
        )))
    );
    assert_eq!(w.anchor().count(), 2);
    assert!(w.metrics(&Simulation).stopped);
    assert!(w.job(task(2)).unwrap().reserved);
    let snapshot = reader.recv().unwrap();
    assert_eq!(snapshot.stop, Some(Stop::Audit));
    assert_eq!(snapshot.point(2).unwrap().status.phase, Phase::Failed);
    assert!(reader.recv().is_none());
    drop(w);
    assert_eq!(store.reopen().unwrap_err(), Error::Unverified);
    let prefix =
        Replay::inspect_prefix(&store.directory, &mut store.history, store.anchor).unwrap();
    assert!(prefix.audit_suffix);
    assert_eq!(prefix.status(task(1)).unwrap().phase, Phase::Failed);
    assert_eq!(prefix.status(task(2)), None);
}

#[test]
fn loss_of_stream_custody_after_sync_never_publishes_an_unconfirmed_batch() {
    let mut store = Store::new();
    store.fail_stream = Some(3);
    let mut w = store.worker();
    submit(&mut w, 1).unwrap();
    submit(&mut w, 2).unwrap();
    assert_eq!(send(&mut w, 1, 3, Command::Fail), Err(Error::Retention));
    assert_eq!(submit(&mut w, 3), Err(Error::Stopped));
    assert!(w.metrics(&Simulation).stopped);
    assert!(w.job(task(2)).unwrap().reserved);
    let mut reader = w.subscribe().unwrap();
    let snapshot = reader.recv().unwrap();
    assert_eq!(snapshot.stop, Some(Stop::Retention));
    assert_eq!(snapshot.cursor(), 1);
    drop(w);
    let bytes = fs::read(store.path()).unwrap();
    assert_eq!(store.reopen().unwrap_err(), Error::Unverified);
    let prefix =
        Replay::inspect_prefix(&store.directory, &mut store.history, store.anchor).unwrap();
    assert_eq!(prefix.events().len(), 1);
    assert!(prefix.stream_suffix_bytes > 0 && prefix.audit_suffix);
    assert_eq!(fs::read(store.path()).unwrap(), bytes);
}

#[test]
fn replay_matches_each_audit_entry_without_request_or_offer_text() {
    let mut store = Store::recorded();
    let head = store.anchor.unwrap();
    assert_eq!(head.audit(), store.audit);
    let persisted = serde_json::to_vec(&head).unwrap();
    store.anchor = Some(serde_json::from_slice(&persisted).unwrap());
    let replay = store.reopen().unwrap();
    let page = store.history.export(store.audit, 0..3).unwrap();
    assert_eq!(replay.events().len(), 3);
    for (event, entry) in replay.events().iter().zip(page.entries()) {
        assert_eq!(&event.entry, entry);
        assert_eq!(event.entry.record.id, stamp(event.sequence).command_id);
    }
    let bytes = fs::read(store.path()).unwrap();
    for hidden in [
        "Inspect only",
        "synthetic graph",
        "guaranteed",
        "instruction",
        "Read only",
    ] {
        assert!(
            !bytes
                .windows(hidden.len())
                .any(|window| window == hidden.as_bytes())
        );
    }
}

#[test]
fn attached_and_abandoned_readers_do_not_own_the_worker() {
    let mut store = Store::new();
    let mut w = store.worker();
    let mut readers = (0..MAX_READERS)
        .map(|_| w.subscribe().unwrap())
        .collect::<Vec<_>>();
    assert!(matches!(w.subscribe(), Err(Error::Capacity)));
    readers.pop();
    let mut live = w.subscribe().unwrap();
    let consumer = thread::spawn(move || {
        let mut next = 1;
        while let Some(view) = live.recv() {
            for n in next..=view.cursor() {
                assert_eq!(view.point(n as u32).unwrap().sequence, n as u32);
            }
            next = view.cursor() + 1;
        }
        next - 1
    });
    submit(&mut w, 1).unwrap();
    drop(readers);
    for seq in 2..=32 {
        send(&mut w, 1, seq, Command::Recheck).unwrap();
    }
    send(&mut w, 1, 33, Command::Fail).unwrap();
    drop(w);
    assert_eq!(consumer.join().unwrap(), 33);
    assert_eq!(store.reopen().unwrap().events().len(), 33);
}

#[test]
fn backpressure_does_not_evict_a_queued_job_or_duplicate_a_retry() {
    let mut store = Store::new();
    let mut w = store.worker();
    for n in 1..=9 {
        submit(&mut w, n).unwrap();
    }
    assert_eq!(
        submit(&mut w, 10),
        Err(Error::Scheduler(scheduler::Error::Overflow))
    );
    w.withdraw(&Simulation, task(9), id(13)).unwrap();
    submit(&mut w, 10).unwrap();
    w.update(
        &Simulation,
        Budget {
            revision: 2,
            ..budget(9)
        },
    )
    .unwrap();
    submit(&mut w, 1).unwrap();
    assert_eq!(w.anchor().count(), 9);
    drop(w);
    let replay = store.reopen().unwrap();
    assert_eq!(
        replay.events().iter().map(|e| e.task).collect::<Vec<_>>(),
        (1..=8).chain([10]).map(task).collect::<Vec<_>>()
    );
}

#[test]
fn absent_stale_or_foreign_anchor_cannot_certify_a_complete_stream() {
    let mut store = Store::new();
    let mut w = store.worker();
    let stale = w.anchor();
    submit(&mut w, 1).unwrap();
    drop(w);
    let mut other = Store::new();
    assert_eq!(
        Replay::open(&store.directory, &mut store.history, None).unwrap_err(),
        Error::Unverified
    );
    assert_eq!(
        Replay::open(&store.directory, &mut store.history, Some(stale)).unwrap_err(),
        Error::Unverified
    );
    assert_eq!(
        Replay::open(&store.directory, &mut other.history, store.anchor).unwrap_err(),
        Error::Unverified
    );
}

#[test]
fn changing_a_verdict_without_changing_frame_length_invalidates_replay() {
    let mut store = Store::recorded();
    let mut bytes = fs::read(store.path()).unwrap();
    let pos = bytes.windows(9).position(|s| s == b"Completed").unwrap();
    bytes[pos..pos + 9].copy_from_slice(b"Cancelled");
    fs::write(store.path(), &bytes).unwrap();
    assert_eq!(store.reopen().unwrap_err(), Error::Unverified);
    assert_eq!(fs::read(store.path()).unwrap(), bytes);
}

#[test]
fn reordered_truncated_and_extra_bytes_remain_untouched() {
    let mut store = Store::recorded();
    let bytes = fs::read(store.path()).unwrap();
    let mut swapped = bytes.clone();
    let last = bytes.len() - 2048;
    swapped[last - 2048..].rotate_left(2048);
    let mut extra = bytes.clone();
    extra.push(0);
    for bad in [swapped, bytes[..bytes.len() - 1].to_vec(), extra] {
        fs::write(store.path(), &bad).unwrap();
        assert_eq!(store.reopen().unwrap_err(), Error::Unverified);
        assert_eq!(fs::read(store.path()).unwrap(), bad);
    }
}

#[test]
fn replay_rejects_linked_or_public_files_even_if_bytes_match() {
    let mut store = Store::recorded();
    let other = store.temp.path().join("other");
    fs::rename(store.path(), &other).unwrap();
    symlink(&other, store.path()).unwrap();
    assert!(store.reopen().is_err());
    fs::remove_file(store.path()).unwrap();
    fs::hard_link(&other, store.path()).unwrap();
    assert_eq!(store.reopen().unwrap_err(), Error::UnsafeStore);
    fs::remove_file(other).unwrap();
    fs::set_permissions(store.path(), Permissions::from_mode(0o644)).unwrap();
    assert_eq!(store.reopen().unwrap_err(), Error::UnsafeStore);
}

// One 4 KiB page each for the audit and stream. The second audit entry
// fits. The second stream frame crosses the page boundary by 49 bytes.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "run separately with TMPDIR on an empty 8 KiB tmpfs with 4 KiB pages"]
fn disk_full_during_a_terminal_frame_fences_the_worker() {
    use std::io::ErrorKind::StorageFull;
    let mut store = Store::new();
    let mut w = store.worker();
    let mut reader = w.subscribe().unwrap();
    submit(&mut w, 1).unwrap();
    let first = w.anchor();
    assert_eq!(
        send(&mut w, 1, 2, Command::Fail),
        Err(Error::Io(StorageFull))
    );
    assert!(w.metrics(&Simulation).stopped);
    assert_eq!(w.anchor(), first);
    assert_eq!(submit(&mut w, 2), Err(Error::Stopped));
    let last = reader.recv().unwrap();
    assert_eq!(last.stop, Some(Stop::Storage(StorageFull)));
    assert_eq!(last.cursor(), 1);
    assert_eq!(
        last.latest(task(1)).unwrap().status.outcome(),
        Outcome::Unknown
    );
    drop(w);
    assert_eq!(store.audit.count(), 2);
    assert_eq!(store.anchor, Some(first));
    let bytes = fs::read(store.path()).unwrap();
    assert_eq!(store.reopen().unwrap_err(), Error::Unverified);
    let prefix =
        Replay::inspect_prefix(&store.directory, &mut store.history, store.anchor).unwrap();
    assert!(prefix.audit_suffix);
    assert!(prefix.stream_suffix_bytes > 0 && prefix.stream_suffix_bytes < 2048);
    assert_eq!(prefix.events().len(), 1);
    assert_eq!(fs::read(store.path()).unwrap(), bytes);
}

#[test]
fn a_lost_owner_cannot_issue_an_event_or_restore_a_failed_job() {
    let mut store = Store::new();
    let mut w = store.worker();
    submit(&mut w, 1).unwrap();
    assert_eq!(
        w.send(&Simulation, task(1), id(99), stamp(2), Command::Observe),
        Err(Error::Scheduler(scheduler::Error::StaleOwner))
    );
    send(&mut w, 1, 3, Command::Fail).unwrap();
    assert!(send(&mut w, 1, 4, Command::Evidence(reference(3))).is_err());
    drop(w);
    let replay = store.reopen().unwrap();
    assert_eq!(replay.events().len(), 3);
    let last = replay.events().last().unwrap();
    assert_eq!(last.rejection, Some(Rejection::Terminal));
    assert_eq!(last.status.phase, Phase::Failed);
    assert_eq!(
        last.entry.observation,
        Observation::ProviderClaim(Outcome::Success)
    );
}

#[test]
fn a_changed_file_stops_publication_without_overwriting_the_suffix() {
    use std::io::Write;
    let mut store = Store::new();
    let path = store.path();
    let mut worker = store.worker();
    submit(&mut worker, 1).unwrap();
    File::options()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(b"unexpected")
        .unwrap();
    let before = fs::read(&path).unwrap();
    assert_eq!(send(&mut worker, 1, 2, Command::Fail), Err(Error::Changed));
    assert_eq!(worker.anchor().count(), 1);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(worker.update(&Simulation, budget(2)), Err(Error::Stopped));
}

#[test]
fn unsupported_dispatch_retains_only_the_missing_capability_name() {
    let mut store = Store::new();
    let mut worker = store.worker();
    worker
        .submit(
            &Simulation,
            ticket(1),
            stamp(1),
            request(1).as_bytes(),
            offer(2),
        )
        .unwrap();
    assert_eq!(worker.metrics(&Simulation).reserved, 0);
    drop(worker);
    let replay = store.reopen().unwrap();
    let unsupported = replay.events().first().unwrap();
    assert_eq!(unsupported.status.phase, Phase::Unsupported);
    assert_eq!(unsupported.missing.as_deref(), Some("offline"));
}

#[test]
fn scheduler_backpressure_preserves_terminal_commands_and_the_oldest_cursor() {
    let mut store = Store::new();
    let mut w = store.worker();
    let mut reader = w.subscribe().unwrap();
    submit(&mut w, 1).unwrap();
    let limit = (runtime::MAX_EVENTS - 5 * runtime::MAX_TASKS) as u32;
    for seq in 2..=limit {
        send(&mut w, 1, seq, Command::Recheck).unwrap();
    }
    assert_eq!(
        send(&mut w, 1, limit + 1, Command::Disconnect),
        Err(Error::Scheduler(scheduler::Error::Runtime(
            runtime::Error::Capacity
        )))
    );
    assert!(!w.metrics(&Simulation).stopped);
    send(&mut w, 1, limit + 2, Command::Cancel).unwrap();
    send(&mut w, 1, limit + 3, Command::ConfirmCancellation).unwrap();
    let view = reader.recv().unwrap();
    assert_eq!(view.skipped, limit as usize + 1);
    assert_eq!(view.point(1).unwrap().record.id, stamp(1).command_id);
    assert_eq!(view.latest(task(1)).unwrap().status.phase, Phase::Cancelled);
    drop(w);
    let replay = store.reopen().unwrap();
    assert_eq!(replay.events().len(), view.cursor());
    assert_eq!(
        replay.status(task(1)),
        Some(view.latest(task(1)).unwrap().status)
    );
}

#[test]
fn concurrent_open_and_creation_cannot_replace_the_active_stream() {
    let mut store = Store::new();
    let other = Store::new();
    let directory = store.directory.try_clone().unwrap();
    let mut w = store.worker();
    submit(&mut w, 1).unwrap();
    let mut history = other.history;
    assert_eq!(
        Replay::open(&directory, &mut history, Some(w.anchor())).unwrap_err(),
        Error::Busy
    );
    assert!(matches!(
        Worker::create(
            &directory,
            &mut history,
            other.audit,
            budget(1),
            |_| Ok(()),
            |_| Ok(())
        ),
        Err(Error::Io(std::io::ErrorKind::AlreadyExists))
    ));
    drop(w);
    assert_eq!(store.reopen().unwrap().events().len(), 1);
}

#[test]
fn a_modified_audit_cannot_support_an_intact_stream() {
    let mut store = Store::recorded();
    let path = store.temp.path().join("history");
    let mut bytes = fs::read(&path).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(path, bytes).unwrap();
    assert_eq!(store.reopen().unwrap_err(), Error::Unverified);
}
