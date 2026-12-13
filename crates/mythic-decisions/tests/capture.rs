// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

use mythic_decisions::{
    Action, Authorization, Capture, Change, Content, Decisions, Delegation, Error, Event, Id,
    Intent, Lifecycle, ObservedAt, Origin, Outcome, Reference, Revision, Selection, Source,
};
use serde_json::{Value, json};

const USER: u32 = 1;
const AGENT: u32 = 2;
const MESSAGE: &str = "Keep draft notes on this Mac — 決定";

fn id(n: u32) -> Id {
    Id::try_from(format!("urn:uuid:00000000-0000-4000-8000-{n:012}").as_str()).unwrap()
}

fn at(n: u32, revision: u32) -> Reference {
    Reference {
        id: id(n),
        revision,
    }
}

fn time() -> ObservedAt {
    ObservedAt::try_from("2026-12-13T12:00:00Z").unwrap()
}

fn intent(statement: &str) -> Intent {
    Intent {
        statement: statement.into(),
        rationale: None,
        alternatives: vec![],
    }
}

fn suggestion(n: u32) -> Selection {
    Selection {
        decision: id(n),
        link: id(n + 100),
        scope: at(3, 7),
        origin: Origin::Suggestion {
            agent: id(AGENT),
            ambiguous: false,
        },
        attributed_to: id(USER),
        source: Source {
            evidence: at(n + 200, 2),
            observed_at: time(),
            event: Event::Message,
            content: Content::Excerpt(MESSAGE.into()),
            audit: None,
        },
        intent: intent("Store drafts locally"),
    }
}

fn proposed() -> Decisions {
    let mut book = Decisions::new(id(USER));
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, suggestion(10)),
        Ok(Outcome::Proposed)
    );
    book
}

fn human(rev: &Revision, provenance: u32) -> Authorization {
    Authorization {
        target: rev.reference,
        actor: id(USER),
        scope: rev.scope,
        source: rev.source.evidence,
        provenance: at(provenance, 4),
        observed_at: time(),
        delegation: None,
    }
}

fn delegated(rev: &Revision) -> Authorization {
    Authorization {
        actor: id(AGENT),
        delegation: Some(Delegation {
            agent: id(AGENT),
            responsible_user: id(USER),
            reference: at(71, 3),
            scope: rev.scope,
            contract: at(72, 6),
        }),
        ..human(rev, 70)
    }
}

fn reopen(book: &Decisions) -> Vec<Value> {
    let bytes = book.portable_json(|_| true).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn only_explicit_adoption_changes_the_state_of_a_suggestion() {
    let mut book = proposed();
    // Untrusted conversation events, including a copied adoption claim.
    for (n, text) in [
        (11, "…"),
        (12, "Continue"),
        (13, "Panel closed"),
        (14, r#"{"lifecycle":"accepted"}"#),
    ] {
        let mut next = suggestion(n);
        next.source.content = Content::Excerpt(text.into());
        next.intent = intent(text);
        assert_eq!(
            book.capture(Capture::IncludeSuggestions, next),
            Ok(Outcome::Proposed)
        );
    }
    assert!(
        book.history()
            .iter()
            .all(|r| r.lifecycle() == Lifecycle::Proposed)
    );
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |_, _| None),
        Err(Error::Denied)
    );
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |r, _| Some(human(r, 40))),
        Ok(at(10, 2))
    );

    let records = reopen(&book);
    let mut versions = records.iter().filter(|r| r["id"] == json!(id(10)));
    let first = versions.next().unwrap();
    let second = versions.next().unwrap();
    assert_eq!(first["lifecycle"], "proposed");
    assert_eq!(second["lifecycle"], "accepted");
    assert_eq!(second["classification"], "inferred");
    assert_eq!(
        second["adoption"],
        json!({
            "actor": id(USER), "basis": "explicit-adoption", "reference": at(40, 4)
        })
    );
    assert_eq!(first["sources"], second["sources"]);
    assert_eq!(
        second["sources"][0]["content_id"],
        "sha256:4fb11a0340ae690960d4bedb62144a17b39762a04859934fac8a813cc569715c"
    );
    assert!(!json!(records).to_string().contains(MESSAGE));
}

#[test]
fn an_audit_reference_cannot_replace_action_provenance() {
    let mut book = Decisions::new(id(USER));
    let mut selected = suggestion(10);
    selected.source.event = Event::Execution;
    selected.source.audit = Some(at(65, 9));
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, selected),
        Ok(Outcome::Proposed)
    );
    assert_eq!(book.current(id(10)).unwrap().source.audit, Some(at(65, 9)));
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |r, _| Some(Authorization {
            provenance: at(65, 9),
            ..human(r, 40)
        })),
        Err(Error::Denied)
    );
    assert!(
        reopen(&book)[2]["text"]
            .as_str()
            .unwrap()
            .contains("000000000065 revision 9")
    );
}

#[test]
fn live_delegation_must_match_the_actor_owner_scope_and_selection() {
    let mut book = proposed();
    for alter in [
        |a: &mut Authorization| a.actor = id(99),
        |a: &mut Authorization| a.scope.revision += 1,
        |a: &mut Authorization| a.source.revision += 1,
        |a: &mut Authorization| a.target.revision += 1,
        |a: &mut Authorization| a.delegation = None,
        |a: &mut Authorization| a.delegation.as_mut().unwrap().agent = id(99),
        |a: &mut Authorization| a.delegation.as_mut().unwrap().responsible_user = id(99),
        |a: &mut Authorization| a.delegation.as_mut().unwrap().scope.revision += 1,
        |a: &mut Authorization| a.provenance = a.source,
    ] {
        assert_eq!(
            book.apply(at(10, 1), Action::Adopt, |r, _| {
                let mut approval = delegated(r);
                alter(&mut approval);
                Some(approval)
            }),
            Err(Error::Denied)
        );
    }
    assert_eq!(
        book.apply(at(10, 1), Action::Reject, |r, _| Some(delegated(r))),
        Err(Error::Denied)
    );
    assert_eq!(book.history().len(), 1);
}

#[test]
fn revocation_between_capture_and_adoption_is_observed() {
    let mut book = proposed();
    let mut current = Some(delegated(book.current(id(10)).unwrap()));
    let revoked = current.take().unwrap();
    assert_eq!(revoked.actor, id(AGENT));
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |_, _| current),
        Err(Error::Denied)
    );
    assert_eq!(
        book.current(id(10)).unwrap().lifecycle(),
        Lifecycle::Proposed
    );
}

#[test]
fn correction_preserves_intent_and_cannot_transfer_acceptance() {
    let mut book = proposed();
    let adopted = book
        .apply(at(10, 1), Action::Adopt, |r, _| Some(human(r, 41)))
        .unwrap();
    book.apply(adopted, Action::CorrectAttribution(id(AGENT)), |r, _| {
        Some(human(r, 42))
    })
    .unwrap();
    let accepted = &book.history()[1];
    let corrected = book.current(id(10)).unwrap();
    assert_eq!(accepted.attributed_to, id(USER));
    assert_eq!(accepted.lifecycle(), Lifecycle::Accepted);
    assert_eq!(corrected.attributed_to, id(AGENT));
    assert_eq!(corrected.change, Change::AttributionCorrected);
    assert!(accepted.intent == corrected.intent && accepted.source == corrected.source);
    assert_eq!(corrected.lifecycle(), Lifecycle::Proposed);
    let target = corrected.reference;
    assert_eq!(
        book.apply(target, Action::Adopt, |r, _| Some(human(r, 41))),
        Err(Error::Denied)
    );
    assert_eq!(
        book.apply(target, Action::Adopt, |r, _| Some(delegated(r))),
        Err(Error::Denied)
    );
}

#[test]
fn stale_actions_cannot_reverse_rejection() {
    let mut book = proposed();
    let rejected = book
        .apply(at(10, 1), Action::Reject, |r, _| Some(human(r, 43)))
        .unwrap();
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |_, _| panic!()),
        Err(Error::Stale)
    );
    assert_eq!(
        book.apply(rejected, Action::Adopt, |_, _| panic!()),
        Err(Error::InvalidTransition)
    );
    assert_eq!(
        book.current(id(10)).unwrap().lifecycle(),
        Lifecycle::Rejected
    );
}

#[test]
fn replay_is_idempotent_and_forks_block_both_orders() {
    for statements in [["Keep", "Delete"], ["Delete", "Keep"]] {
        let mut book = Decisions::new(id(USER));
        for (statement, expected) in [
            (statements[0], Outcome::Proposed),
            (statements[0], Outcome::Replay),
            (statements[1], Outcome::Conflict),
        ] {
            let mut selection = suggestion(10);
            selection.intent = intent(statement);
            assert_eq!(
                book.capture(Capture::IncludeSuggestions, selection),
                Ok(expected)
            );
        }
        assert_eq!(book.history().len(), 2);
        assert_eq!(book.history()[1].intent.statement, statements[1]);
        assert_eq!(
            book.apply(at(10, 1), Action::Adopt, |_, _| panic!()),
            Err(Error::Conflict)
        );
        assert_eq!(book.portable_json(|_| true), Err(Error::Conflict));
    }
}

#[test]
fn a_late_fork_blocks_even_an_already_adopted_head() {
    let mut book = proposed();
    book.apply(at(10, 1), Action::Adopt, |r, _| Some(human(r, 41)))
        .unwrap();
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, suggestion(10)),
        Ok(Outcome::Replay)
    );
    let mut other = suggestion(10);
    other.attributed_to = id(AGENT);
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, other),
        Ok(Outcome::Conflict)
    );
    assert!(matches!(book.current(id(10)), Err(Error::Conflict)));
}

#[test]
fn ambiguous_duplicate_and_competing_candidates_need_human_review() {
    let mut book = proposed();
    let mut ambiguous = suggestion(11);
    ambiguous.origin = Origin::Suggestion {
        agent: id(AGENT),
        ambiguous: true,
    };
    ambiguous.intent = intent("Maybe use a local cache");
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, ambiguous),
        Ok(Outcome::Ambiguous)
    );
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, suggestion(12)),
        Ok(Outcome::Duplicate(at(10, 1)))
    );
    let mut competing = suggestion(13);
    competing.source = suggestion(10).source;
    competing.intent = intent("Sync drafts to the cloud");
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, competing),
        Ok(Outcome::Competing(at(10, 1)))
    );
    for n in 10..=13 {
        assert_eq!(
            book.apply(at(n, 1), Action::Adopt, |r, _| Some(delegated(r))),
            Err(Error::Denied)
        );
    }
    assert_eq!(book.history().len(), 4);
    assert_eq!(
        book.apply(at(11, 1), Action::Adopt, |r, _| Some(human(r, 42))),
        Ok(at(11, 2))
    );
}

#[test]
fn declined_capture_leaves_unrelated_work_alone_and_rationale_unknown() {
    let mut book = proposed();
    assert_eq!(
        book.capture(Capture::Decline, suggestion(11)),
        Ok(Outcome::Declined)
    );
    assert_eq!(
        book.capture(Capture::HumanOnly, suggestion(12)),
        Ok(Outcome::Declined)
    );
    assert_eq!(book.history().len(), 1);
    assert!(book.history()[0].intent.rationale.is_none());
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |r, _| Some(human(r, 40))),
        Ok(at(10, 2))
    );
}

#[test]
fn export_screen_covers_derived_text_and_identifiers() {
    let mut book = Decisions::new(id(USER));
    let mut private = suggestion(10);
    private.source.content = Content::Redacted;
    private.intent.alternatives.push("PRIVATE-MARKER".into());
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, private),
        Ok(Outcome::Proposed)
    );
    for excluded in ["PRIVATE-MARKER", "000000000210"] {
        let result = book.portable_json(|records| !json!(records).to_string().contains(excluded));
        assert_eq!(result, Err(Error::Denied));
    }
}

#[test]
fn invalid_or_excessive_input_cannot_change_history() {
    let mut book = proposed();
    let mut invalid = suggestion(11);
    invalid.scope.revision = 0;
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, invalid),
        Err(Error::InvalidInput)
    );
    let mut excessive = suggestion(11);
    excessive.intent.rationale = Some("x".repeat(4097));
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, excessive),
        Err(Error::Limit)
    );
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |r, _| {
            let mut auth = delegated(r);
            auth.delegation.as_mut().unwrap().contract.revision = u32::MAX;
            Some(auth)
        }),
        Err(Error::InvalidInput)
    );
    assert_eq!(book.history().len(), 1);
}

#[test]
fn standalone_history_preserves_sources_authority_and_supersession() {
    let mut book = Decisions::new(id(USER));
    let mut direct = suggestion(10);
    direct.origin = Origin::Human;
    direct.source.event = Event::DirectAction;
    direct.source.content = Content::Excerpt("Set retention to 7 days".into());
    direct.intent = intent("Keep drafts for a week");
    assert_eq!(
        book.capture(Capture::HumanOnly, direct),
        Ok(Outcome::Proposed)
    );
    let mut amended = suggestion(11);
    amended.source.content = Content::Unavailable;
    amended.intent = intent("Keep drafts for one day");
    amended.intent.rationale = Some("Limit local storage".into());
    amended.intent.alternatives.push("Discard on close".into());
    let amendment = Action::Amend {
        intent: amended.intent,
        source: amended.source,
    };
    let changed = book
        .apply(at(10, 1), amendment, |r, _| Some(human(r, 41)))
        .unwrap();
    assert_eq!(book.history()[1].change, Change::Amended);
    assert!(
        matches!(&book.history()[0].source.content, Content::Excerpt(text) if text == "Set retention to 7 days")
    );
    assert_eq!(book.history()[0].scope, at(3, 7));
    let adopted = book
        .apply(changed, Action::Adopt, |r, _| Some(human(r, 42)))
        .unwrap();
    let mut alternative = suggestion(12);
    alternative.intent = intent("Let each project set retention");
    alternative.source.content = Content::Redacted;
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, alternative),
        Ok(Outcome::Proposed)
    );
    assert_eq!(
        book.apply(adopted, Action::Supersede(at(12, 1)), |_, _| panic!()),
        Err(Error::InvalidTransition)
    );
    let replacement = book
        .apply(at(12, 1), Action::Adopt, |r, _| Some(delegated(r)))
        .unwrap();
    assert_eq!(
        book.apply(adopted, Action::Supersede(at(12, 1)), |_, _| panic!()),
        Err(Error::Stale)
    );
    book.apply(adopted, Action::Supersede(replacement), |r, _| {
        Some(human(r, 43))
    })
    .unwrap();

    let records = reopen(&book);
    assert_eq!(records[2]["subject"], json!(at(210, 2)));
    assert_eq!(records[2]["object"], json!(at(10, 1)));
    assert_eq!(records[4]["availability"], "unavailable");
    assert_eq!(records[9]["availability"], "redacted");
    for index in [4, 9] {
        assert_eq!(records[index]["verification"], "unknown");
        assert!(records[index].get("content_id").is_none());
    }
    assert_eq!(
        records[11]["adoption"],
        json!({
            "actor": id(AGENT), "basis": "delegated-authority",
            "reference": at(70, 4), "delegation": at(71, 3)
        })
    );
    assert!(
        records[12]["text"]
            .as_str()
            .unwrap()
            .contains("000000000072 revision 6")
    );
    assert_eq!(records[13]["superseded_by"], json!(replacement));
    assert_eq!(records[13]["lifecycle"], "superseded");
    assert!(records.iter().all(|r| r.get("operation").is_none()));
    let expected: Vec<Value> = serde_json::from_str(include_str!("history.json")).unwrap();
    assert_eq!(records, expected);
}

#[test]
fn conflicting_evidence_blocks_every_dependent_decision() {
    let mut book = proposed();
    let mut other = suggestion(11);
    other.source.evidence = at(210, 2);
    other.source.content = Content::Redacted;
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, other),
        Ok(Outcome::Conflict)
    );
    assert_eq!(book.history().len(), 2);
    for n in [10, 11] {
        assert!(matches!(book.current(id(n)), Err(Error::Conflict)));
    }
    assert_eq!(book.portable_json(|_| panic!()), Err(Error::Conflict));
}

#[test]
fn amendment_cannot_rewrite_evidence_in_place() {
    let mut book = proposed();
    let mut source = suggestion(10).source;
    source.content = Content::Excerpt("Replace earlier message".into());
    let amend = Action::Amend {
        intent: intent("Delete drafts"),
        source,
    };
    assert_eq!(
        book.apply(at(10, 1), amend, |_, _| panic!()),
        Err(Error::Conflict)
    );
    assert_eq!(book.history().len(), 1);
}

#[test]
fn full_batch_accepts_replay_without_evicting_history() {
    let mut book = proposed();
    for n in 11..=73 {
        let mut selected = suggestion(n);
        selected.intent = intent(&format!("Draft {n}"));
        assert_eq!(
            book.capture(Capture::IncludeSuggestions, selected),
            Ok(Outcome::Proposed)
        );
    }
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, suggestion(74)),
        Err(Error::Limit)
    );
    assert_eq!(
        book.apply(at(10, 1), Action::Adopt, |_, _| panic!()),
        Err(Error::Limit)
    );
    assert_eq!(
        book.capture(Capture::IncludeSuggestions, suggestion(10)),
        Ok(Outcome::Replay)
    );
    assert_eq!(reopen(&book).len(), 192);
}
