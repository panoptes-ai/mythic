// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use mythic_core::inspection::*;
use mythic_core::replay::*;
use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

#[test]
fn pinned_source_survives_an_unrelated_selection_until_following_again() {
    let mut review = Review::default();
    review.follow(File::Gate);
    review.toggle_pin();
    review.select(Scenario::Disconnect, Moment::Verified);
    assert_eq!(
        review.source,
        Source {
            file: File::Gate,
            line: 379
        }
    );
    review.toggle_pin();
    assert_eq!(review.source.line, 377);
}

#[test]
fn old_results_cannot_revive_a_removed_check_even_after_reset() {
    let mut review = Review::default();
    let original = review.run.inspected();
    review.run.advance(Revision::Simulated, Support::Removed);
    let old = review.run.begin_lookup().unwrap();
    review.run.advance(Revision::Tested, Support::Recorded);
    review.run.advance(Revision::Simulated, Support::Removed);
    let current = review.run.begin_lookup().unwrap();
    assert!(!review.run.finish_lookup(old, Support::Recorded));
    assert!(review.run.finish_lookup(current, Support::Unavailable));
    assert!(!review.run.finish_lookup(current, Support::Recorded));
    assert_eq!(review.run.inspected(), original);
    assert_eq!(
        review.run.current(),
        (Revision::Simulated, Support::Unavailable)
    );
}

#[test]
fn changing_case_fences_a_pending_lookup() {
    let mut review = Review::default();
    let old = review.run.begin_lookup().unwrap();
    review.select(Scenario::Disconnect, Moment::Revoked);
    assert!(!review.run.finish_lookup(old, Support::Recorded));
}

#[test]
fn independent_checks_on_the_same_proposal_cannot_verify_each_other() {
    let mut process = Inspection::new(Target {
        selection: "disconnect",
        evidence: "child still present",
        revision: "45dfad2",
    });
    let mut queue = Inspection::new(Target {
        selection: "disconnect",
        evidence: "slot still reserved",
        revision: "77aaf97",
    });
    // Both requests concern the same proposal and have the same generation.
    // Neither fixture observed the combined behavior.
    for check in [&mut process, &mut queue] {
        check.advance("combined proposal", Support::MissingBaseline);
    }
    let child = process.begin_lookup().unwrap();
    let slot = queue.begin_lookup().unwrap();
    assert!(!queue.finish_lookup(child, Support::Recorded));
    assert!(!process.finish_lookup(slot, Support::Recorded));
    assert!(queue.finish_lookup(slot, Support::Unavailable));
    assert!(process.finish_lookup(child, Support::Unavailable));
    assert_eq!(process.inspected().revision, "45dfad2");
    assert_eq!(queue.inspected().revision, "77aaf97");
}

#[test]
fn absent_baseline_and_invalidated_predicate_keep_the_original_anchor() {
    let source = Target {
        selection: "stock 0",
        evidence: "Catalog.visible",
        revision: "e1",
    };
    let mut view = Inspection::new(source);
    view.advance("e2", Support::MissingBaseline);
    assert_eq!(view.current(), ("e2", Support::MissingBaseline));
    view.advance("e3", Support::Removed);
    assert_eq!(view.inspected(), source);
    assert_eq!(view.current(), ("e3", Support::Removed));
}

#[test]
fn visiting_u_does_not_reassign_failed_evidence_or_restore_old_authority() {
    let e2 = Target {
        selection: "b1",
        evidence: "E2",
        revision: "a1",
    };
    let mut view = Inspection::new(e2);
    let from_u = view.bookmark(("E2 heading", 3));
    view.advance("D3 revoked", Support::Unavailable);
    assert_eq!(view.resume(from_u), Some(("E2 heading", 3)));
    assert_eq!(view.inspected(), e2);
    assert_eq!(view.current(), ("D3 revoked", Support::Unavailable));
}

fn batch(first: u32) -> Batch {
    std::array::from_fn(|i| first + i as u32)
}

fn poll(viewer: &mut Viewer) -> Poll<Option<Snapshot>> {
    pin!(viewer.next_snapshot()).poll(&mut Context::from_waker(Waker::noop()))
}

#[test]
fn stalled_viewer_retains_every_id_with_one_pending_snapshot() {
    let (mut journal, mut viewer) = Journal::with_viewer();
    assert_eq!(poll(&mut viewer), Poll::Pending);
    for first in (1..=RECORDS).step_by(BATCH as usize) {
        journal.append(&batch(first)).unwrap();
    }
    assert!(journal.records().iter().copied().eq(1..=RECORDS));
    assert_eq!(journal.append(&batch(RECORDS + 1)), Err(Rejected::Full));
    assert_eq!(
        poll(&mut viewer),
        Poll::Ready(Some(Snapshot {
            processed: RECORDS,
            updates: 1
        }))
    );
    assert!(!journal.pending().unwrap());
    drop(journal);
    assert_eq!(poll(&mut viewer), Poll::Ready(None));
}

#[test]
fn duplicate_gap_and_shutdown_do_not_mutate_the_record() {
    let (mut journal, viewer) = Journal::with_viewer();
    journal.append(&batch(1)).unwrap();
    assert_eq!(journal.append(&batch(1)), Err(Rejected::OutOfOrder));
    assert_eq!(journal.append(&batch(102)), Err(Rejected::OutOfOrder));
    drop(viewer);
    assert_eq!(journal.append(&batch(101)), Err(Rejected::Closed));
    assert_eq!(journal.records().len(), BATCH as usize);
}

#[test]
fn new_case_rejects_an_old_return_point() {
    let mut review = Review::default();
    let point = review.run.bookmark("acknowledgment");
    review.select(Scenario::Disconnect, Moment::Revoked);
    assert_eq!(review.run.resume(point), None);
}

#[test]
fn optional_inspection_can_return_to_stock_zero_without_changing_the_decision() {
    let case = Target {
        selection: 0,
        evidence: "E1",
        revision: "n1",
    };
    let view = Inspection::new(case);
    let from_source = view.bookmark("D1 visibility");
    assert_eq!(view.resume(from_source), Some("D1 visibility"));
    assert_eq!(view.inspected(), case);
    assert_eq!(view.current(), ("n1", Support::Recorded));
}

#[test]
fn corrupt_middle_id_cannot_publish_a_partial_batch() {
    let (mut journal, mut viewer) = Journal::with_viewer();
    let mut input = batch(1);
    input[55] = 55;
    assert_eq!(journal.append(&input), Err(Rejected::OutOfOrder));
    assert_eq!(poll(&mut viewer), Poll::Pending);
    assert!(journal.records().is_empty());
    journal.append(&batch(1)).unwrap();
    assert_eq!(journal.records(), batch(1));
}

#[test]
fn many_publications_wake_a_waiting_consumer_once() {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        task::Wake,
    };
    struct Counter(AtomicUsize);
    impl Wake for Counter {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
    let (mut journal, mut viewer) = Journal::with_viewer();
    let counter = Arc::new(Counter(AtomicUsize::new(0)));
    let waker = Waker::from(counter.clone());
    let mut cx = Context::from_waker(&waker);
    let mut next = pin!(viewer.next_snapshot());
    assert!(next.as_mut().poll(&mut cx).is_pending());
    journal.append(&batch(1)).unwrap();
    journal.append(&batch(101)).unwrap();
    assert_eq!(counter.0.load(Ordering::Relaxed), 1);
    assert_eq!(
        next.poll(&mut cx),
        Poll::Ready(Some(Snapshot {
            processed: 200,
            updates: 1
        }))
    );
}

#[test]
fn history_restores_the_pinned_location_without_restoring_support() {
    let mut review = Review::default();
    let mut history = History::default();
    review.follow(File::Gate);
    review.toggle_pin();
    history.record(&review, (9, 72));
    review.select(Scenario::Disconnect, Moment::Verified);
    review.output = true;
    review.run.advance(Revision::Simulated, Support::Removed);
    assert_eq!(history.travel(false, &mut review, (0, 45)), Some((9, 72)));
    assert_eq!(review.run.inspected().selection, Scenario::Acknowledgment);
    assert_eq!(
        review.source,
        Source {
            file: File::Gate,
            line: 379
        }
    );
    assert!(review.pinned && !review.output);
    assert_eq!(
        review.run.current(),
        (Revision::Simulated, Support::Removed)
    );
    assert_eq!(history.travel(true, &mut review, (9, 72)), Some((0, 45)));
    assert!(review.output);
}

#[test]
fn navigation_discards_the_oldest_location_and_abandoned_branch() {
    let mut review = Review::default();
    let mut history = History::default();
    for line in 0..100 {
        history.record(&review, line);
    }
    for line in (30..100).rev() {
        assert_eq!(history.travel(false, &mut review, line + 1), Some(line));
    }
    assert!(!history.can_go(false));
    history.record(&review, 30);
    assert!(!history.can_go(true));
}
