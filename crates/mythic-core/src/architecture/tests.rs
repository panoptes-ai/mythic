// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use sha2::{Digest, Sha256};

#[test]
fn projection_matches_the_validated_sample_and_exact_source_spans() {
    // The separate MAP-05 relationships suite checks Context::validate and
    // Checked::assertions. Tie this projection to exactly those inputs.
    let map = Map::<()>::default();
    let code = map.excerpts().unwrap();
    for (input, digest) in [
        (
            include_str!("../../../mythic-relationships/fixtures/records.json"),
            "967eb8c8781a84f758ef8e5d2a26f30806e933bc3dd3524e71577b8a964535d6",
        ),
        (
            include_str!("../../../mythic-relationships/fixtures/relationships.json"),
            "214e61d00e72aed13aad9c8bd93181429dfb53ab0481f64a9555bb3084ff017b",
        ),
        (
            Item::Review.document().unwrap().2,
            "85471ab1991680f3a7ff3732b1e37d7119d49946cbc7d6ceba5aba1e86ed9015",
        ),
        (
            Item::Transfer.document().unwrap().2,
            "f6d998152e3187d3a3be65046ecc4a11dcb0d2233251f87d9275284d2335ee4d",
        ),
        (
            Item::Agent.document().unwrap().2,
            "a2a18c6380feed163773a5e977af1dcdf7285ae07254c6c3bcd2d3dad605a189",
        ),
        (
            code.main,
            "1361df3a8fb682f43e15f08dc2ad1a853ee461c3bd6f054dc119fea90d75ed12",
        ),
        (
            code.header,
            "ef41a6325cf801530172616e15a0b185d2a8fd6049d8ef6419a3092584dc0bc0",
        ),
    ] {
        let expected: [u8; 32] =
            std::array::from_fn(|i| u8::from_str_radix(&digest[i * 2..i * 2 + 2], 16).unwrap());
        assert_eq!(Sha256::digest(input).as_slice(), expected);
    }
    assert_eq!(&code.main[6..24], "#include \"queue.h\"");
    assert_eq!(&code.header[0..20], "void enqueue(void);\n");
    assert_eq!(
        map.items()
            .map(|i| (i.record().unwrap(), i.basis()))
            .collect::<Vec<_>>(),
        [
            ((25, 1), Basis::Statement),
            ((24, 1), Basis::Alternative),
            ((23, 2), Basis::Inference),
            ((20, 1), Basis::Statement),
            ((21, 1), Basis::Statement),
            ((22, 1), Basis::Statement),
            ((23, 1), Basis::Inference),
            ((26, 1), Basis::Statement),
            ((27, 1), Basis::Inference),
            ((28, 1), Basis::Observation),
            ((29, 1), Basis::Statement),
        ]
    );
}

#[test]
fn travel_restores_the_exact_revision_and_drops_abandoned_forward_history() {
    let mut map = Map::default();
    for n in 0..64 {
        map.visit(
            if n % 2 == 0 {
                Item::FirstScan
            } else {
                Item::Replaced
            },
            n,
        );
    }
    assert_eq!(map.previous.len(), 60);
    assert_eq!(map.travel(false, 64), Some(63));
    assert_eq!(map.selected().record(), Some((23, 1)));
    assert_eq!(map.travel(true, 63), Some(64));
    assert_eq!(map.selected().record(), Some((23, 2)));
    map.travel(false, 64);
    map.visit(Item::Review, 63);
    assert!(!map.can_travel(true));
}

#[test]
fn a_new_suggestion_and_reload_leave_human_choices_and_undo_intact() {
    let mut map = Map::<()>::default();
    let note = map
        .suggest(&map.inspection(), Owner::Relay, "See the review")
        .unwrap();
    assert_eq!(map.active(), Item::Review);
    map.visit(note, ());
    map.accept(&map.inspection()).unwrap();
    for change in [Change::Competitor, Change::Files(Files::Original)] {
        let request = map.begin(change);
        assert!(map.finish(request));
        assert_eq!(map.active(), note);
        assert_eq!(map.status(Item::Review), Status::Original);
    }
    assert_eq!(map.note(note).unwrap().target, Item::Review);
    map.visit(Item::Incoming, ());
    map.accept(&map.inspection()).unwrap();
    assert_eq!(map.status(note), Status::Earlier);
    assert_eq!(map.undo(&map.inspection()), Ok(note));
    assert_eq!(map.undo(&map.inspection()), Ok(Item::Review));
    assert_eq!(map.status(note), Status::Suggested);
    assert_eq!(map.status(Item::Replaced), Status::Replaced);
    assert_eq!(map.status(Item::Agent), Status::Suggested);
    assert_eq!(map.note(note).unwrap().reason.as_ref(), "See the review");
}

#[test]
fn stale_acceptance_and_replayed_writes_fail_closed() {
    let mut map = Map::<()>::default();
    assert!(!map.visit(Item::Incoming, ()));
    map.visit(Item::Agent, ());
    let confirm = map.inspection();
    map.visit(Item::FirstScan, ());
    assert_eq!(map.accept(&map.inspection()), Err(Error::Unavailable));
    map.travel(false, ());
    assert_eq!(map.accept(&confirm), Err(Error::Stale));
    let current = map.inspection();
    map.accept(&current).unwrap();
    assert_eq!(map.undo(&current), Err(Error::Stale));
    let rename = map.inspection();
    map.set_pins(&rename, &[Item::FirstScan, Item::Review])
        .unwrap();
    assert_eq!(map.rename(&rename, "Conflict"), Err(Error::Stale));
    assert_eq!(
        map.set_pins(&map.inspection(), &[Item::FirstScan; 2]),
        Err(Error::Invalid)
    );
    assert_eq!(map.pins().len(), 2);
}

#[test]
fn stale_restore_cannot_disclose_denied_code_or_change_the_inspection() {
    let mut map = Map::<()>::default();
    map.visit(Item::FirstScan, ());
    let pins = [Item::FirstScan, Item::Review];
    map.set_pins(&map.inspection(), &pins).unwrap();
    map.rename(&map.inspection(), "受信箱 📌").unwrap();
    let note = map
        .suggest(&map.inspection(), Owner::Relay, "Review")
        .unwrap();
    let missing = map.begin(Change::Files(Files::Renamed));
    assert!(map.excerpts().is_none());
    map.finish(missing);
    assert!(map.excerpts().unwrap().historical);
    assert!(map.unresolved(Item::FirstScan));
    assert!(!map.unresolved(Item::Review));
    let stale = map.begin(Change::Files(Files::Original));
    let denied = map.begin(Change::Files(Files::Denied));
    map.visit(note, ());
    assert!(map.finish(denied));
    assert!(!map.finish(stale));
    assert!(map.excerpts().is_none());
    assert_eq!(map.selected(), note);
    assert_eq!(map.accept(&map.inspection()), Err(Error::Unavailable));
    let obsolete = map.inspection();
    let restore = map.begin(Change::Files(Files::Original));
    map.finish(restore);
    assert_eq!(map.accept(&obsolete), Err(Error::Stale));
    assert!(map.can_accept());
    assert!(!map.excerpts().unwrap().historical);
    assert_eq!(map.pins(), pins);
    assert_eq!(map.name(), "受信箱 📌");
}

#[test]
fn input_is_bounded_and_cannot_spoof_a_revision_or_omit_a_reason() {
    let mut map = Map::<()>::default();
    map.set_pins(&map.inspection(), &[Item::Review]).unwrap();
    for name in ["one\ntwo", "\u{202e}1r", &"📌".repeat(25)] {
        assert_eq!(map.rename(&map.inspection(), name), Err(Error::Invalid));
    }
    for reason in ["  ", "\0", &"🦀".repeat(251)] {
        assert_eq!(
            map.suggest(&map.inspection(), Owner::Relay, reason),
            Err(Error::Invalid)
        );
    }
    assert_eq!(
        map.suggest(&map.inspection(), Owner::Spool, "Same"),
        Err(Error::Invalid)
    );
    for _ in 0..MAX_NOTES {
        map.suggest(&map.inspection(), Owner::Relay, "A\n理由")
            .unwrap();
    }
    assert_eq!(
        map.suggest(&map.inspection(), Owner::Gateway, "more"),
        Err(Error::Full)
    );
}
