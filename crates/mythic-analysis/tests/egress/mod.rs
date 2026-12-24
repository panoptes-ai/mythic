// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Only this synthetic test host has an outbound boundary, entirely in memory.
use std::num::NonZeroU64;

use mythic_context::{
    Binding, Collection, CollectionEvidence, Context, Denial, Exchange, Harness, Origin, Provider,
    Selector, Sensitivity, Source, SourceRef, Traffic,
};

use super::{CATALOG, Declarations, Kind, local};

const fn n(value: u64) -> NonZeroU64 {
    NonZeroU64::new(value).unwrap()
}

const FILE: SourceRef = SourceRef {
    id: n(1),
    revision: n(4),
};
const SUMMARY: SourceRef = SourceRef {
    id: n(2),
    revision: n(7),
};

fn policy<'a>(sources: &'a [Source<'a>], allowed: &'a [SourceRef]) -> Context<'a> {
    let binding = Binding {
        owner: n(1),
        exchange: Exchange { id: n(9) },
        harness: Harness {
            provider: Provider::Claude,
            mode: n(1),
            collection: Collection::SuppliedOnly,
        },
    };
    Context {
        binding,
        policy_revision: n(2),
        authority: Ok(Traffic::Simulation),
        evidence: Some(CollectionEvidence {
            reference: n(3),
            binding,
            policy_revision: n(2),
        }),
        allowed,
        sources,
    }
}

fn sources(summary: &str) -> [Source<'_>; 2] {
    [
        Source {
            key: FILE,
            origin: Origin::Repository,
            sensitivity: Sensitivity::Shareable,
            parents: &[],
            text: CATALOG,
        },
        Source {
            key: SUMMARY,
            origin: Origin::Summary,
            sensitivity: Sensitivity::Shareable,
            parents: &[FILE],
            text: summary,
        },
    ]
}

fn summary() -> String {
    let a = local(&[("catalog.rs", CATALOG)], &Declarations);
    let (kind, link) = a.cues().next().unwrap();
    assert_eq!(kind, Kind::Owns);
    format!(
        "Possible owner of {}: {}",
        &CATALOG[link.to.range.clone()],
        &CATALOG[link.from.range.clone()]
    )
}

#[test]
fn excluded_input_blocks_its_summary() {
    let summary = summary();
    let sources = sources(&summary);
    let selector = Selector::new(policy(&sources, &[SUMMARY]));
    assert_eq!(
        selector.select(&[SUMMARY]).err(),
        Some(Denial::Excluded(FILE))
    );
    assert!(selector.disclosure().is_none());
}

#[test]
fn withdrawal_after_selection_prevents_delivery() {
    let summary = summary();
    let sources = sources(&summary);
    let current = policy(&sources, &[FILE, SUMMARY]);
    let binding = current.binding;
    let mut selector = Selector::new(current);
    let batch = selector.select(&[SUMMARY]).unwrap();
    let mut revoked = policy(&sources, &[SUMMARY]);
    revoked.policy_revision = n(3);
    revoked.evidence = None;
    selector.replace(revoked);
    let result = selector.simulate(binding, batch, |_| panic!("revoked summary escaped"));
    assert_eq!(result.err(), Some(Denial::Stale));
    assert!(selector.disclosure().is_none());
}

#[test]
fn simulated_review_receives_only_the_selected_summary_once() {
    let summary = summary();
    let sources = sources(&summary);
    let current = policy(&sources, &[FILE, SUMMARY]);
    let binding = current.binding;
    let mut selector = Selector::new(current);
    let batch = selector.select(&[SUMMARY]).unwrap();
    selector
        .simulate(binding, batch, |items| {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].text, "Possible owner of Pricing: Café");
            Ok(())
        })
        .unwrap();
    assert_eq!(
        selector.select(&[SUMMARY]).err(),
        Some(Denial::AlreadyDisclosed)
    );
}

#[test]
fn oversized_input_fails_before_simulation() {
    let text = "x".repeat(64 * 1024);
    let sources = sources(&text);
    let selector = Selector::new(policy(&sources, &[FILE, SUMMARY]));
    assert_eq!(selector.select(&[SUMMARY]).err(), Some(Denial::Limit));
    assert!(selector.disclosure().is_none());
}
