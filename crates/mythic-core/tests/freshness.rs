// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use Branch::{KeepTime, Retry};
use Freshness::{Current, Pending, Stale};
use mythic_core::architecture::{
    freshness::*,
    links::{Decision, Links, ProductChange, Record, Relation, Selection},
};

#[test]
fn every_interleaved_prefix_matches_a_full_rescan() {
    let parallel = Edit {
        source: Source {
            branch: KeepTime,
            revision: 4,
        },
        rule: Rule::Saved,
    };
    for edits in [
        [parallel, FIRST_EDIT, SECOND_EDIT],
        [FIRST_EDIT, parallel, SECOND_EDIT],
        [FIRST_EDIT, SECOND_EDIT, parallel],
    ] {
        let mut view = Comparison::default();
        let held = Comparison::HELD;
        for (i, &next) in edits.iter().enumerate() {
            assert_eq!(view.append(next), Ok(true));
            for branch in [Retry, KeepTime] {
                let snapshot = view.snapshot(branch).unwrap();
                let baseline = Source {
                    branch,
                    revision: 3,
                };
                let latest = edits[..=i]
                    .iter()
                    .rev()
                    .find(|edit| edit.source.branch == branch)
                    .copied()
                    .unwrap_or(Edit {
                        source: baseline,
                        rule: Rule::Saved,
                    });
                assert_eq!(snapshot.latest, latest);
                let changed = latest.source != baseline;
                let expected = [
                    (
                        Target::Working(latest.source),
                        if changed { Pending } else { Current },
                    ),
                    (
                        Target::Tested(baseline),
                        if changed { Stale } else { Current },
                    ),
                    (Target::Adopted(Record(31, 2)), Current),
                    (Target::Observed(Record(28, 1)), Current),
                    (Target::Proposed(Record(33, 1)), Current),
                ];
                for (claim, (target, freshness)) in CLAIMS.into_iter().zip(expected) {
                    assert_eq!(snapshot.evidence(claim), Evidence { target, freshness });
                }
            }
        }
        assert_eq!(held, ProductChange::Retry.record());
        assert_eq!(
            view.snapshot(Retry).unwrap().latest.rule.prediction(),
            "10:45"
        );
        assert_eq!(
            view.snapshot(KeepTime).unwrap().latest.rule.prediction(),
            "10:00"
        );
    }
}

#[test]
fn a_late_analysis_cannot_replace_a_newer_one_or_refresh_a_test() {
    let mut view = Comparison::default();
    view.append(FIRST_EDIT).unwrap();
    let old = view.begin(Retry).unwrap();
    assert!(view.begin(Retry).is_none());
    view.append(SECOND_EDIT).unwrap();
    let current = view.begin(Retry).unwrap();
    assert!(view.finish(current.clone()));
    assert!(!view.finish(old));
    assert!(!view.finish(current));
    let snapshot = view.snapshot(Retry).unwrap();
    assert_eq!(snapshot.analyzed, SECOND_EDIT.source);
    assert_eq!(snapshot.evidence(Claim::Deadline).freshness, Current);
    assert_eq!(snapshot.evidence(Claim::Check).freshness, Stale);
}

#[test]
fn revisiting_the_same_source_requires_fresh_work() {
    let mut view = Comparison::default();
    view.append(FIRST_EDIT).unwrap();
    let old = view.begin(Retry).unwrap();
    view.cancel(Retry);
    let fresh = view.begin(Retry).unwrap();
    assert!(!view.finish(old));
    assert!(view.finish(fresh));
}

#[test]
fn identical_retry_keeps_the_one_outstanding_analysis() {
    let mut view = Comparison::default();
    view.append(FIRST_EDIT).unwrap();
    let work = view.begin(Retry).unwrap();
    assert_eq!(view.append(FIRST_EDIT), Ok(false));
    assert!(view.finish(work));
}

#[test]
fn divergent_retries_fence_only_the_affected_branch_in_either_order() {
    let alternate = Edit {
        rule: Rule::Saved,
        ..FIRST_EDIT
    };
    for (one, two) in [(FIRST_EDIT, alternate), (alternate, FIRST_EDIT)] {
        let mut view = Comparison::default();
        let other = view.snapshot(KeepTime);
        view.append(one).unwrap();
        let work = view.begin(Retry).unwrap();
        assert_eq!(view.append(two), Err(Gap::Conflict));
        assert!(!view.finish(work));
        assert_eq!(view.snapshot(Retry), Err(Gap::Conflict));
        assert_eq!(view.snapshot(KeepTime), other);
    }
}

#[test]
fn a_missing_prefix_needs_replay_even_if_the_next_edit_is_available() {
    let mut view = Comparison::default();
    assert_eq!(view.append(SECOND_EDIT), Err(Gap::Missing));
    assert_eq!(view.append(FIRST_EDIT), Err(Gap::Missing));
    let mut replay = Comparison::default();
    replay.append(FIRST_EDIT).unwrap();
    replay.append(SECOND_EDIT).unwrap();
    assert_eq!(replay.snapshot(Retry).unwrap().latest, SECOND_EDIT);
}

#[test]
fn an_unknown_suffix_cannot_be_cleared_by_an_old_result() {
    let mut view = Comparison::default();
    view.append(FIRST_EDIT).unwrap();
    let work = view.begin(Retry).unwrap();
    view.missing_suffix(Retry);
    assert!(!view.finish(work));
    assert_eq!(view.snapshot(Retry), Err(Gap::Missing));
}

#[test]
fn capacity_never_evicts_an_old_revision_silently() {
    let mut view = Comparison::default();
    let edit = |revision| Edit {
        source: Source {
            branch: Retry,
            revision,
        },
        rule: Rule::FromNow,
    };
    let end = u8::try_from(MAX_EDITS + 3).unwrap();
    for revision in 4..end {
        view.append(edit(revision)).unwrap();
    }
    assert_eq!(view.append(FIRST_EDIT), Ok(false));
    assert_eq!(view.append(edit(end)), Err(Gap::Capacity));
    assert_eq!(view.snapshot(Retry), Err(Gap::Capacity));
}

#[test]
fn correcting_the_retry_link_preserves_its_exact_revision_through_undo() {
    let mut links = Links::default();
    let link = Decision::First
        .links()
        .find(|l| l.change() == ProductChange::Retry)
        .unwrap();
    links
        .visit(&links.inspection(), Selection::Linked(link))
        .unwrap();
    links
        .correct(
            &links.inspection(),
            Relation::Contradicts,
            "Restarts the clock",
        )
        .unwrap();
    assert_eq!(
        links.sample().and_then(retry_link),
        Some((Record(60, 2), Relation::Contradicts))
    );
    links.undo(&links.inspection()).unwrap();
    assert_eq!(
        links.sample().and_then(retry_link),
        Some((Record(60, 1), Relation::Supports))
    );
    links.revoke();
    assert!(links.sample().and_then(retry_link).is_none());
}
