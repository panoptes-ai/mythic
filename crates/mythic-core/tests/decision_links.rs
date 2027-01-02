// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use mythic_core::architecture::{Error, MAX_NOTES, links::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[test]
fn both_directions_keep_exact_revision_and_basis() {
    let mut ids = Vec::new();
    for l in LINKS {
        assert!(l.decision().links().any(|r| r == l));
        assert!(l.change().links().any(|r| r == l));
        assert!(!ids.contains(&l.original()));
        ids.push(l.original());
        let items = l.evidence().iter().map(|e| e.item()).collect::<Vec<_>>();
        assert_eq!(
            items
                .iter()
                .map(|i| i.record().unwrap())
                .collect::<Vec<_>>(),
            [(29, 1), (25, 1), (28, 1), (27, 1)]
        );
        assert_eq!(
            items
                .iter()
                .map(|i| i.document().map(|d| d.1))
                .collect::<Vec<_>>(),
            [Some(12), Some(12), Some(13), None]
        );
    }
    let first = Decision::First.links().next().unwrap();
    let start = Selection::Linked(first);
    let other = start.follow(ProductChange::Display);
    assert_eq!(other.link().unwrap().original(), Record(65, 1));
    assert_eq!(other.follow(ProductChange::Retry), start);
    assert_eq!(start.change().expected(), Some(Behavior::KeepDeadline));
    assert_eq!(other.change().expected(), Some(Behavior::CommonCutoff));
}

#[test]
fn unexplained_rename_has_no_inferred_decision_or_expected_behavior() {
    let mut window = Links::default();
    let target = Selection::Linked(WEEK).follow(ProductChange::Rename);
    assert_eq!(target, Selection::Unknown);
    assert_eq!(target.change().expected(), None);
    window.visit(&window.inspection(), target).unwrap();
    assert_eq!(
        window.correct(&window.inspection(), Relation::Supports, "guess"),
        Err(Error::Unavailable)
    );
    assert_eq!(window.pin(&window.inspection()), Err(Error::Unavailable));
}

#[test]
fn correction_and_undo_preserve_competition_and_source() {
    for (a, b) in [(DAY, WEEK), (WEEK, DAY)] {
        let mut window = Links::default();
        assert_eq!(a.decision().conflict(), Some(b.decision()));
        window
            .visit(&window.inspection(), Selection::Linked(a))
            .unwrap();
        let seen = window.inspection();
        window
            .correct(&seen, Relation::Contradicts, "  Duration is disputed.  ")
            .unwrap();
        assert_eq!(
            window.correct(&seen, Relation::Supports, "retry"),
            Err(Error::Stale)
        );
        assert_eq!(window.sample().unwrap().relation(b), Relation::Related);
        window.undo(&window.inspection()).unwrap();
        let data = window.sample().unwrap();
        assert_eq!(data.relation(a), Relation::Related);
        let previous = data.history(a).next().unwrap();
        assert!(previous.undone);
        assert_eq!(previous.reason.as_ref(), "Duration is disputed.");
        assert_eq!(previous.relation, Relation::Contradicts);
        let statement = previous.link.decision().statement();
        assert_eq!(statement.adoption, Adoption::Proposed);
        assert_eq!(statement.source, a.decision().statement().source);
    }
}

#[test]
fn old_visits_and_revoked_results_cannot_reveal_or_edit() {
    let mut window = Links::default();
    window.pin(&window.inspection()).unwrap();
    let before = window.inspection();
    window.visit(&before, Selection::Linked(DAY)).unwrap();
    window
        .visit(&window.inspection(), Selection::Linked(WEEK))
        .unwrap();
    assert_eq!(window.pin(&before), Err(Error::Stale));
    let reload = window.begin_check();
    assert!(window.sample().is_none());
    window.revoke();
    assert!(!window.finish_check(reload, true));
    assert!(window.sample().is_none());
    assert_eq!(window.pin(&window.inspection()), Err(Error::Unavailable));
    let stale = window.begin_check();
    let fresh = window.begin_check();
    assert!(!window.finish_check(stale, true));
    assert!(window.finish_check(fresh, false));
    assert!(window.sample().is_none());
    let restore = window.begin_check();
    assert!(window.finish_check(restore.clone(), true));
    assert!(!window.finish_check(restore, true));
    let data = window.sample().unwrap();
    assert_eq!(data.pins(), &[WEEK]);
    assert_eq!(data.selected(), Selection::Linked(WEEK));
    assert!(Links::default().sample().unwrap().pins().is_empty());
}

#[test]
fn reasons_and_undo_history_are_bounded() {
    let mut window = Links::default();
    for reason in [" ", "\u{202e}", &"🌿".repeat(251)] {
        assert_eq!(
            window.correct(&window.inspection(), Relation::Supports, reason),
            Err(Error::Invalid)
        );
    }
    for _ in 0..MAX_NOTES {
        window
            .correct(&window.inspection(), Relation::Supports, &"🌿".repeat(250))
            .unwrap();
        window.undo(&window.inspection()).unwrap();
    }
    assert_eq!(
        window.correct(&window.inspection(), Relation::Supports, "extra"),
        Err(Error::Full)
    );
}

// Only the synthetic Dispatch namespace. There is no loader or export API in
// the application. Keep local navigation ("Related") out of portable claims.
fn id(n: u8) -> String {
    format!("urn:uuid:00000000-0000-4000-8000-{n:012}")
}

fn reference(Record(n, rev): Record) -> Value {
    json!({"id":id(n),"revision":rev})
}

fn base(r: Record, kind: &str, text: &str) -> Value {
    json!({"schema_version":0,"id":id(r.0),"revision":r.1,"kind":kind,
        "classification":"explicit","lifecycle":"proposed","sources":[],
        "text":text,"observed_at":"2026-12-02T12:00:00Z"})
}

fn source(s: &Statement) -> Value {
    use std::fmt::Write;
    let mut digest = String::from("sha256:");
    for byte in Sha256::digest(s.excerpt) {
        write!(digest, "{byte:02x}").unwrap();
    }
    json!([{"reference":format!("{}#r{}",id(s.source.0),s.source.1),
        "content_id":digest}])
}

fn decision(d: Decision) -> Value {
    let s = d.statement();
    if d == Decision::Day {
        let records: Vec<Value> = serde_json::from_str(include_str!(
            "../../mythic-relationships/fixtures/records.json"
        ))
        .unwrap();
        let r = records
            .into_iter()
            .find(|v| v["id"] == id(s.record.0) && v["revision"] == s.record.1)
            .unwrap();
        assert_eq!(r["text"], s.excerpt);
        return r;
    }
    let mut r = base(s.record, "decision", s.title);
    r["sources"] = source(&s);
    match s.adoption {
        Adoption::Explicit | Adoption::Superseded { .. } => {
            r["adoption"] =
                json!({"actor":id(92),"basis":"explicit-adoption","reference":reference(s.source)});
            if let Adoption::Superseded { by } = s.adoption {
                r["lifecycle"] = json!("superseded");
                r["superseded_by"] = reference(by.statement().record);
            } else {
                r["lifecycle"] = json!("accepted");
            }
        }
        Adoption::Delegated { grant } => {
            r["adoption"] = json!({"actor":id(93),"basis":"delegated-authority",
                "reference":reference(Record(56,1)),"delegation":reference(grant)});
            r["lifecycle"] = json!("accepted");
        }
        Adoption::Proposed => {}
    }
    r
}

fn projection(data: &Sample) -> Vec<Value> {
    let mut records: Vec<_> = ProductChange::Retry
        .links()
        .map(|l| decision(l.decision()))
        .collect();
    for c in [
        ProductChange::Retry,
        ProductChange::Display,
        ProductChange::Rename,
    ] {
        records.push(base(c.record(), "change", c.title()));
    }
    // An absent adoption source, an unavailable grant and a redacted
    // adoption source are distinct. None can authorize an action.
    for (n, status) in [(52, "unavailable"), (56, "redacted")] {
        let mut evidence = base(Record(n, 1), "evidence", "External authority evidence");
        evidence["availability"] = json!(status);
        evidence["verification"] = json!("unknown");
        records.push(evidence);
    }
    for link in LINKS {
        let s = link.decision().statement();
        let original = (link.original(), link.proposal(), "Agent proposal");
        for (key, relation, reason) in std::iter::once(original).chain(
            data.history(link)
                .map(|e| (e.record, e.relation, e.reason.as_ref())),
        ) {
            let predicate = match relation {
                Relation::Supports => "supports",
                Relation::Contradicts => "contradicts",
                Relation::Related => continue,
            };
            let mut r = base(key, "relationship", reason);
            r["subject"] = reference(s.record);
            r["object"] = reference(link.change().record());
            r["predicate"] = json!(predicate);
            r["sources"] = source(&s);
            if key == link.original() {
                r["classification"] = json!("inferred");
            } else {
                r["text"] = json!(format!(
                    "Human correction of agent link {}. {reason}",
                    link.original()
                ));
            }
            records.push(r);
        }
    }
    // The desktop graph may enable serde_json/preserve_order. v0 always uses sorted keys.
    for record in &mut records {
        record.sort_all_objects();
    }
    records
}

fn screened(records: &[Value], screen: impl FnOnce(&[u8]) -> bool) -> Option<Vec<u8>> {
    let mut unique = Vec::<&Value>::new();
    for r in records {
        if let Some(old) = unique
            .iter()
            .find(|old| old["id"] == r["id"] && old["revision"] == r["revision"])
        {
            if *old != r {
                return None;
            }
        } else {
            unique.push(r);
        }
    }
    let mut bytes = serde_json::to_vec_pretty(&unique).ok()?;
    bytes.push(b'\n');
    screen(&bytes).then_some(bytes)
}

#[test]
fn conflicting_replays_block_the_entire_projection_in_either_order() {
    let a = decision(Decision::Utc);
    let mut b = a.clone();
    b["text"] = json!("Disputed copy");
    for pair in [[a.clone(), b.clone()], [b, a.clone()]] {
        assert!(screened(&pair, |_| panic!("conflict reached screening")).is_none());
    }
    assert_eq!(
        screened(std::slice::from_ref(&a), |_| true),
        screened(&[a.clone(), a], |_| true)
    );
}

#[test]
fn revising_a_proposal_link_cannot_adopt_the_underlying_decision() {
    let mut window = Links::default();
    window
        .correct(
            &window.inspection(),
            Relation::Contradicts,
            "Seven days conflicts with one day.",
        )
        .unwrap();
    let output = projection(window.sample().unwrap());
    let approved = include_bytes!("fixtures/decision-links.json");
    assert!(screened(&output, |all| all == approved).is_none());
    let decision = output.iter().find(|r| r["id"] == id(33)).unwrap();
    assert_eq!(decision["lifecycle"], "proposed");
    assert!(decision.get("adoption").is_none());
    let change = output.iter().find(|r| r["id"] == id(63)).unwrap();
    assert_eq!(change["revision"], 2);
    assert_eq!(change["sources"], decision["sources"]);
    assert_eq!(change["subject"], reference(Record(33, 1)));
    assert_eq!(change["object"], reference(Record(40, 2)));
    assert_eq!(change["predicate"], "contradicts");
}

#[test]
fn screened_v0_preserves_history_and_does_not_confer_authority() {
    let mut window = Links::default();
    let link = Decision::First.links().next().unwrap();
    window
        .visit(&window.inspection(), Selection::Linked(link))
        .unwrap();
    window
        .correct(
            &window.inspection(),
            Relation::Contradicts,
            "The old retry rule reset the clock.",
        )
        .unwrap();
    let records = projection(window.sample().unwrap());
    let find = |key: Record| {
        records
            .iter()
            .find(|r| r["id"] == id(key.0) && r["revision"] == key.1)
    };
    assert!(find(Record(51, 1)).is_none());
    assert_eq!(find(Record(52, 1)).unwrap()["availability"], "unavailable");
    let redacted = find(Record(56, 1)).unwrap();
    assert_eq!(redacted["verification"], "unknown");
    assert!(redacted.get("content_id").is_none());
    assert_eq!(
        find(Record(31, 2)).unwrap()["adoption"]["basis"],
        "explicit-adoption"
    );
    assert_eq!(
        find(Record(32, 2)).unwrap()["adoption"]["delegation"],
        reference(Record(52, 1))
    );
    assert_eq!(
        find(Record(34, 3)).unwrap()["superseded_by"],
        reference(Record(31, 2))
    );
    for key in [Record(7, 1), Record(33, 1)] {
        assert_eq!(find(key).unwrap()["lifecycle"], "proposed");
        assert!(find(key).unwrap().get("adoption").is_none());
    }
    let original = find(Record(60, 1)).unwrap();
    let corrected = find(Record(60, 2)).unwrap();
    for k in ["sources", "subject", "object"] {
        assert_eq!(corrected[k], original[k]);
    }
    assert_eq!(original["predicate"], "supports");
    assert_eq!(corrected["predicate"], "contradicts");
    let fixture = include_bytes!("fixtures/decision-links.json");
    assert!(
        screened(&records, |all| {
            assert!(
                all == fixture,
                "screen did not receive the entire canonical fixture"
            );
            false
        })
        .is_none()
    );
    assert!(screened(&records, |all| all == fixture).unwrap() == fixture);
}
