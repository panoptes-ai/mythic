// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Three-way reconciliation of validated v0 metadata. No source merge,
//! authority inference, Git operations or automatic choice of winner.

use mythic_store::{Error, Snapshot, SnapshotId, Store, content_id};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Immutable v0 address, independent of the containing batch or commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision<'a> {
    pub id: &'a str,
    pub number: u64,
}

fn revision(value: &Value) -> Option<Revision<'_>> {
    Some(Revision {
        id: value.get("id")?.as_str()?,
        number: value.get("revision")?.as_u64()?,
    })
}

fn references(record: &Value) -> impl Iterator<Item = Revision<'_>> {
    [
        &record["subject"],
        &record["object"],
        &record["superseded_by"],
        &record["operation"],
        &record["compensates"],
        &record["adoption"]["reference"],
        &record["adoption"]["delegation"],
    ]
    .into_iter()
    .filter_map(revision)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    Missing(Side),
    ChangedKind,
    Divergent,
    CompetingSuccessors,
}

pub type Conflicts<'a> = BTreeMap<Revision<'a>, BTreeSet<Reason>>;
type Records<'a> = BTreeMap<Revision<'a>, &'a Value>;

/// Retains the original inputs, including unresolved endpoints and branch order.
pub struct Plan<'a> {
    inputs: [&'a Snapshot; 3],
    base: Records<'a>,
    left: Records<'a>,
    right: Records<'a>,
    conflicts: Conflicts<'a>,
}

fn index(snapshot: &Snapshot) -> Result<Records<'_>, Error> {
    snapshot
        .records()
        .iter()
        .map(|value| Ok((revision(value).ok_or(Error::Rejected("revision"))?, value)))
        .collect()
}

// Compare exclusive successors of each identity, and new supersession
// assertions even if the relationships themselves have distinct UUIDs.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Predecessor<'a> {
    Identity(&'a str),
    Replaced(Revision<'a>),
}

fn successors<'a>(
    records: &Records<'a>,
    base: &Records<'a>,
    peer: &Records<'a>,
) -> BTreeMap<Predecessor<'a>, Vec<(Revision<'a>, Revision<'a>)>> {
    let mut result = BTreeMap::<_, Vec<_>>::new();
    for (&key, record) in records {
        if base.contains_key(&key) || peer.get(&key) == Some(record) {
            continue;
        }
        if !peer.contains_key(&key) {
            result
                .entry(Predecessor::Identity(key.id))
                .or_default()
                .push((key, key));
        }
        if record["kind"] == "relationship"
            && record["predicate"] == "supersedes"
            && let (Some(old), Some(new)) =
                (revision(&record["object"]), revision(&record["subject"]))
        {
            result
                .entry(Predecessor::Replaced(old))
                .or_default()
                .push((key, new));
        }
    }
    result
}

// Follow reverse edges once, including cycles and links through other links.
// Reusing a losing branch's link with a different target would change its meaning.
fn exclude_dependants<'a>(records: &Records<'a>, excluded: &mut BTreeSet<Revision<'a>>) {
    if excluded.is_empty() {
        return;
    }
    let mut links = BTreeMap::<_, Vec<_>>::new();
    for (&key, record) in records {
        for endpoint in references(record) {
            links.entry(endpoint).or_default().push(key);
        }
    }
    let mut pending: Vec<_> = excluded.iter().copied().collect();
    while let Some(key) = pending.pop() {
        if let Some(dependants) = links.remove(&key) {
            pending.extend(dependants.into_iter().filter(|k| excluded.insert(*k)));
        }
    }
}

impl<'a> Plan<'a> {
    /// Compare normalized values. An absent base revision never grants deletion.
    pub fn new(base: &'a Snapshot, left: &'a Snapshot, right: &'a Snapshot) -> Result<Self, Error> {
        let inputs = [base, left, right];
        let base = index(base)?;
        let left = index(left)?;
        let right = index(right)?;
        let mut conflicts = Conflicts::new();
        let mut flag = |key, reason| {
            conflicts.entry(key).or_default().insert(reason);
        };
        for &key in base.keys() {
            for (side, branch) in [(Side::Left, &left), (Side::Right, &right)] {
                if !branch.contains_key(&key) {
                    flag(key, Reason::Missing(side));
                }
            }
        }
        let mut kinds = BTreeMap::new();
        let mut seen = BTreeMap::new();
        for (&key, &record) in base.iter().chain(&left).chain(&right) {
            let (prior, kind) = kinds.entry(key.id).or_insert((key, &record["kind"]));
            if *kind != &record["kind"] {
                flag(*prior, Reason::ChangedKind);
                flag(key, Reason::ChangedKind);
            }
            if *seen.entry(key).or_insert(record) != record {
                flag(key, Reason::Divergent);
            }
        }

        let peers = successors(&right, &base, &left);
        for (old, links) in successors(&left, &base, &right) {
            let Some(others) = peers.get(&old) else {
                continue;
            };
            for (key, new) in links {
                for &(other, replacement) in others {
                    if new != replacement {
                        flag(key, Reason::CompetingSuccessors);
                        flag(other, Reason::CompetingSuccessors);
                    }
                }
            }
        }
        Ok(Self {
            inputs,
            base,
            left,
            right,
            conflicts,
        })
    }

    /// Ordered, revision-specific grounds for review.
    pub fn conflicts(&self) -> &Conflicts<'a> {
        &self.conflicts
    }

    /// Base, left and right values, including missing observations.
    pub fn alternatives(&self, key: Revision<'a>) -> [Option<&'a Value>; 3] {
        [&self.base, &self.left, &self.right].map(|records| records.get(&key).copied())
    }

    /// Prepare the union only when review has no outstanding conflict.
    pub fn clean(&self) -> Result<Proposal<'a>, Error> {
        if !self.conflicts.is_empty() {
            return Err(Error::Conflict);
        }
        self.prepare(None)
    }

    /// Bind one explicit side choice to this entire conflict set. The base
    /// remains immutable. Retain the same receipt identities on retry.
    pub fn resolve(&self, choice: Choice<'_>) -> Result<Proposal<'a>, Error> {
        if choice.reviewed != self.inputs.map(Snapshot::id) {
            return Err(Error::Stale);
        }
        if self.conflicts.is_empty() {
            return Err(Error::Rejected("no_conflict"));
        }
        self.prepare(Some(&choice))
    }

    fn prepare(&self, choice: Option<&Choice<'_>>) -> Result<Proposal<'a>, Error> {
        let (chosen, other) = match choice.map_or(Side::Left, |c| c.side) {
            Side::Left => (&self.left, &self.right),
            Side::Right => (&self.right, &self.left),
        };
        let mut result = self.base.clone();
        let base_kinds: BTreeMap<_, _> =
            self.base.iter().map(|(k, v)| (k.id, &v["kind"])).collect();
        for (&key, &record) in chosen {
            if base_kinds
                .get(key.id)
                .is_some_and(|kind| **kind != record["kind"])
                || result
                    .insert(key, record)
                    .is_some_and(|base| base != record)
            {
                return Err(Error::Conflict);
            }
        }

        let contested: BTreeSet<_> = self
            .conflicts
            .iter()
            .filter(|(_, reasons)| {
                reasons
                    .iter()
                    .any(|reason| !matches!(reason, Reason::Missing(_)))
            })
            .map(|(key, _)| key.id)
            .collect();
        let mut excluded = BTreeSet::new();
        for (&key, &record) in other {
            if result.get(&key) != Some(&record) && contested.contains(key.id) {
                excluded.insert(key);
            }
        }
        exclude_dependants(other, &mut excluded);
        for (&key, &record) in other {
            if !excluded.contains(&key) {
                result.entry(key).or_insert(record);
            }
        }
        let reserved = if choice.is_some() { 2 } else { 0 };
        if result.len() + reserved > 256 {
            return Err(Error::Limit);
        }
        result.retain(|key, _| !self.base.contains_key(key));
        let additions: Vec<_> = result.into_values().collect();
        let notes = match choice {
            Some(c) => self.provenance(c, &additions)?,
            None => Vec::new(),
        };
        Ok(Proposal {
            inputs: self.inputs,
            additions,
            notes,
        })
    }

    fn provenance(&self, choice: &Choice<'_>, additions: &[&Value]) -> Result<Vec<Value>, Error> {
        let ids = [choice.review_id, choice.decision_id];
        if choice.basis.len() > 4096
            || choice.basis.trim().is_empty()
            || choice.observed_at.len() != 20
            || [choice.actor, choice.review_id, choice.decision_id]
                .iter()
                .any(|id| id.len() != 45)
        {
            return Err(Error::Rejected("choice"));
        }
        // New provenance must never fill an unrelated dangling endpoint.
        if choice.review_id == choice.decision_id
            || ids.contains(&choice.actor)
            || self.inputs.iter().flat_map(|s| s.records()).any(|r| {
                r["adoption"]["actor"]
                    .as_str()
                    .is_some_and(|actor| ids.contains(&actor))
                    || revision(r)
                        .into_iter()
                        .chain(references(r))
                        .any(|k| ids.contains(&k.id))
            })
        {
            return Err(Error::Conflict);
        }

        let mut sources = Vec::new();
        for (role, input) in ["Base", "Left", "Right"].into_iter().zip(self.inputs) {
            sources.push(json!({"reference":role, "content_id":content_id(&input.export()?)}));
        }
        // Bind the chosen additions without including the receipt in its own digest.
        let mut bytes = serde_json::to_vec(additions).map_err(|_| Error::Rejected("encoding"))?;
        bytes.push(b'\n');
        sources.push(json!({"reference": "Chosen additions", "content_id": content_id(&bytes)}));
        let selected = match choice.side {
            Side::Left => "Left",
            Side::Right => "Right",
        };
        let mut text = format!(
            "Keep base history. Prefer {selected} for disputed additions. Reviewed revisions:"
        );
        for key in self.conflicts.keys() {
            text.push_str(&format!(" {}@{}", key.id, key.number));
            if text.len() > 16384 {
                return Err(Error::Limit);
            }
        }
        Ok(vec![
            json!({
                "schema_version":0, "kind":"change", "id":choice.review_id, "revision":1,
                "observed_at":choice.observed_at, "classification":"explicit",
                "lifecycle":"proposed", "text":text, "sources":sources
            }),
            json!({
                "schema_version":0, "kind":"decision", "id":choice.decision_id, "revision":1,
                "observed_at":choice.observed_at, "classification":"explicit",
                "lifecycle":"accepted", "text":choice.basis, "sources":[],
                "adoption":{"basis":"explicit-adoption", "actor":choice.actor,
                    "reference":{"id":choice.review_id, "revision":1}}
            }),
        ])
    }
}

/// Host-supplied explicit review. Use fresh v4 UUID URNs for the proposed
/// change and adoption decision. These values alone confer no permission.
pub struct Choice<'a> {
    /// Snapshot IDs at review time in base, left, right order.
    pub reviewed: [SnapshotId; 3],
    pub side: Side,
    pub actor: &'a str,
    pub basis: &'a str,
    pub observed_at: &'a str,
    pub review_id: &'a str,
    pub decision_id: &'a str,
}

/// Returned by trusted host code only. Conflict publication also requires
/// verified durable recovery of all three reviewed Git histories.
pub enum Approval {
    Deny,
    Allow,
    AllowWithRetainedHistory([SnapshotId; 3]),
}

/// Exact metadata additions bound to the three snapshots used in planning.
pub struct Proposal<'a> {
    inputs: [&'a Snapshot; 3],
    additions: Vec<&'a Value>,
    notes: Vec<Value>,
}

impl Proposal<'_> {
    /// Includes the proposed review and adoption, if any.
    pub fn additions(&self) -> impl Iterator<Item = &Value> {
        self.additions.iter().copied().chain(&self.notes)
    }

    fn check(&self, live: [&Store; 3]) -> Result<(), Error> {
        for (expected, store) in self.inputs.iter().zip(live) {
            if store.read()?.id() != expected.id() {
                return Err(Error::Stale);
            }
        }
        Ok(())
    }

    /// On a blocking worker, publish to a separate checkout of the base.
    /// Supply the live base, left and right stores in order. Hold input,
    /// authority and retention guards stable through the final store effect.
    /// Replaying the complete result is read-only and grants no authority.
    pub fn publish(
        &self,
        live: [&Store; 3],
        target: &Store,
        mut approve: impl FnMut(&[Value]) -> Approval,
    ) -> Result<SnapshotId, Error> {
        let [base, _, _] = self.inputs;
        let current = target.read()?;
        self.check(live)?;
        if current
            .records()
            .iter()
            .eq(base.records().iter().chain(self.additions()))
        {
            return Ok(current.id());
        }
        if current.id() != base.id() {
            return Err(Error::Stale);
        }
        let bytes = serde_json::to_vec(&self.additions().collect::<Vec<_>>())
            .map_err(|_| Error::Rejected("encoding"))?;
        let mut failure = None;
        let outcome = target.publish(current.id(), &bytes, |batch| {
            let permitted = match approve(batch) {
                Approval::Deny => false,
                Approval::Allow => self.notes.is_empty(),
                Approval::AllowWithRetainedHistory(ids) => ids == self.inputs.map(Snapshot::id),
            };
            if !permitted {
                return false;
            }
            failure = self.check(live).err();
            failure.is_none()
        });
        match (outcome, failure) {
            (Err(Error::Denied), Some(error)) => Err(error),
            (result, _) => result,
        }
    }
}
