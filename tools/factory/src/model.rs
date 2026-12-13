// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

pub const REPOSITORY: &str = "panoptes-ai/mythic";
const EVENT_WINDOW: usize = 100;
pub const LEDGER: &str = "refs/heads/factory/coordination";
pub const POLICY_PATH: &str = "docs/factory/policy.json";
pub const ROADMAP_PATH: &str = "docs/alpha/roadmap.json";
pub type Features = BTreeMap<String, Value>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Scope {
    pub writes: Vec<String>,
    pub reads: Vec<String>,
    pub paths: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prepared {
    pub issue: u64,
    #[serde(flatten)]
    pub scope: Scope,
    pub checks: Vec<Vec<String>>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Policy {
    pub version: u32,
    pub repository: String,
    pub project: u64,
    pub target: String,
    pub ledger: String,
    pub stale_seconds: u64,
    pub maintenance_paths: Vec<String>,
    pub features: BTreeMap<String, Prepared>,
    #[serde(default)]
    pub backlog_issues: BTreeMap<String, u64>,
    pub additional_scopes: BTreeMap<String, Scope>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Claim {
    pub feature: String,
    pub issue: u64,
    #[serde(flatten)]
    pub scope: Scope,
    pub workspace: String,
    pub actor: String,
    pub token: String,
    pub branch: String,
    pub base: String,
    pub policy: String,
    pub packet: String,
    pub updated: u64,
    pub phase: String,
    pub added_scopes: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Check {
    pub command: Vec<String>,
    pub result: String,
    pub output_digest: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Integration {
    pub feature: String,
    pub token: String,
    pub head: String,
    pub target: String,
    pub evidence: Value,
    pub checks: Vec<Check>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    pub version: u32,
    pub claims: BTreeMap<String, Claim>,
    pub integration: Option<Integration>,
    pub events: Vec<Value>,
    // Legacy v1 writers only stored the rolling event window.
    #[serde(default)]
    pub completed: Option<BTreeSet<String>>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            version: 1,
            claims: BTreeMap::new(),
            integration: None,
            events: vec![],
            completed: Some(BTreeSet::new()),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Owner {
    pub workspace: String,
    pub actor: String,
    pub token: String,
}

pub fn digest(value: &impl Serialize) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(value)?)))
}
pub fn string<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v[key]
        .as_str()
        .filter(|v| !v.is_empty())
        .with_context(|| format!("Missing {key}"))
}
pub fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    v[key]
        .as_array()
        .with_context(|| format!("Missing array {key}"))
}
pub fn names(v: &Value, key: &str) -> Result<BTreeSet<String>> {
    array(v, key)?
        .iter()
        .map(|v| v.as_str().map(str::to_owned).context("Expected string"))
        .collect()
}
fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.trim_end_matches('/').split('/').all(|p| {
            !p.is_empty()
                && p != "."
                && p != ".."
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        })
        && !s.ends_with("//")
}
impl Scope {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.writes.is_empty() && !self.paths.is_empty(),
            "Write scope and owned paths required"
        );
        ensure!(
            self.writes
                .iter()
                .chain(&self.reads)
                .chain(&self.paths)
                .all(|s| valid_name(s)),
            "Invalid scope/path"
        );
        Ok(())
    }
    pub fn union(&self, other: &Self) -> Self {
        fn union(a: &[String], b: &[String]) -> Vec<String> {
            a.iter()
                .chain(b)
                .cloned()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        }
        Self {
            writes: union(&self.writes, &other.writes),
            reads: union(&self.reads, &other.reads),
            paths: union(&self.paths, &other.paths),
        }
    }
    pub fn conflicts(&self, other: &Self) -> bool {
        fn overlap(a: &str, b: &str) -> bool {
            let (a, b) = (a.trim_end_matches('/'), b.trim_end_matches('/'));
            a == b || a.starts_with(&format!("{b}/")) || b.starts_with(&format!("{a}/"))
        }
        self.writes.iter().any(|a| {
            other
                .writes
                .iter()
                .chain(&other.reads)
                .any(|b| overlap(a, b))
        }) || self
            .reads
            .iter()
            .any(|a| other.writes.iter().any(|b| overlap(a, b)))
            || self.paths.iter().any(|a| {
                other.paths.iter().any(|b| {
                    a == b
                        || (a.ends_with('/') && b.starts_with(a))
                        || (b.ends_with('/') && a.starts_with(b))
                })
            })
    }
}
pub fn permits(path: &str, paths: &[String]) -> bool {
    paths
        .iter()
        .any(|p| p == path || (p.ends_with('/') && path.starts_with(p)))
}
pub fn parse_policy(policy: &str, roadmap: &str) -> Result<(Policy, Features)> {
    let policy: Policy = serde_json::from_str(policy)?;
    ensure!(
        policy.version == 1
            && policy.repository == REPOSITORY
            && policy.ledger == LEDGER
            && policy.target == "main"
            && policy.stale_seconds > 0
            && policy.project > 0,
        "Unsupported factory policy"
    );
    ensure!(
        policy.maintenance_paths.iter().all(|p| valid_name(p)),
        "Invalid maintenance paths"
    );
    let roadmap: Value = serde_json::from_str(roadmap)?;
    let mut features = Features::new();
    for f in array(&roadmap, "features")? {
        ensure!(
            features
                .insert(string(f, "id")?.to_owned(), f.clone())
                .is_none(),
            "Duplicate feature ID"
        );
    }
    let mut issues = BTreeSet::new();
    for (id, prepared) in &policy.features {
        ensure!(
            features.contains_key(id) && prepared.issue > 0 && issues.insert(prepared.issue),
            "Unknown feature or duplicate issue"
        );
        prepared.scope.validate()?;
        ensure!(
            prepared
                .checks
                .iter()
                .all(|c| !c.is_empty() && c.iter().all(|a| !a.is_empty())),
            "Invalid verification commands"
        );
    }
    for (id, &issue) in &policy.backlog_issues {
        ensure!(
            features.contains_key(id)
                && !policy.features.contains_key(id)
                && issue > 0
                && issues.insert(issue),
            "Invalid or duplicate backlog issue"
        );
    }
    for scope in policy.additional_scopes.values() {
        scope.validate()?;
    }
    Ok((policy, features))
}
pub fn readiness(feature: &Value, prepared: &Prepared, rows: &BTreeMap<u64, Value>) -> Vec<String> {
    let result = (|| -> Result<()> {
        let row = rows
            .get(&prepared.issue)
            .context("Issue missing from Project")?;
        ensure!(
            row["state"] == "OPEN" && row["status"] == "Ready" && row["archived"] == false,
            "Requires open, active issue explicitly Ready"
        );
        validate_issue(string(feature, "id")?, row)?;
        validate_handoff(feature)
    })();
    result
        .err()
        .map(|e| vec![e.to_string()])
        .unwrap_or_default()
}
pub fn validate_issue(id: &str, row: &Value) -> Result<()> {
    ensure!(
        array(row, "labels")?.contains(&json!("type:feature"))
            && string(row, "title")?.starts_with(&format!("{id}:")),
        "Feature identity/type does not match"
    );
    Ok(())
}

pub fn validate_handoff(feature: &Value) -> Result<()> {
    let h = &feature["handoff"];
    ensure!(
        h["state"] == "ready" && array(h, "blockers")?.is_empty(),
        "Handoff blocked"
    );
    for key in ["deliverables", "steps", "examples", "verification_commands"] {
        ensure!(!array(h, key)?.is_empty(), "Missing handoff {key}");
    }
    for key in ["decision_limits", "successor_handoff"] {
        string(h, key)?;
    }
    let artifacts = array(h, "prerequisite_artifacts")?;
    let mut actual = BTreeSet::new();
    for artifact in artifacts {
        ensure!(
            actual.insert(string(artifact, "feature")?.to_owned()),
            "Duplicate prerequisite"
        );
        ensure!(artifact["accepted"] == true, "Unaccepted prerequisite");
        string(artifact, "revision")?;
        string(artifact, "artifact_url")?;
    }
    ensure!(
        actual == names(feature, "deps")?,
        "Prerequisite coverage missing"
    );
    Ok(())
}

pub fn packet(feature: &Value, prepared: &Prepared) -> Result<String> {
    digest(&json!({"feature": feature, "scope": prepared}))
}
pub fn current_reservation(claim: &Claim, policy: &Policy, features: &Features) -> Result<()> {
    let prepared = policy
        .features
        .get(&claim.feature)
        .context("Feature scope removed")?;
    let feature = features.get(&claim.feature).context("Feature removed")?;
    ensure!(
        packet(feature, prepared)? == claim.packet,
        "Accepted handoff/scope changed; release and replan"
    );
    let mut expected = prepared.scope.clone();
    for name in &claim.added_scopes {
        expected = expected.union(
            policy
                .additional_scopes
                .get(name)
                .context("Additional scope revoked")?,
        );
    }
    let empty = Scope {
        writes: vec![],
        reads: vec![],
        paths: vec![],
    };
    ensure!(
        expected.union(&empty) == claim.scope.union(&empty),
        "Reserved scope no longer matches reviewed policy"
    );
    Ok(())
}
impl State {
    pub fn validate(&self) -> Result<()> {
        ensure!(self.version == 1, "Unsupported ledger version");
        for (id, c) in &self.claims {
            ensure!(&c.feature == id && c.issue > 0, "Invalid claim identity");
            ensure!(
                [
                    &c.workspace,
                    &c.actor,
                    &c.token,
                    &c.branch,
                    &c.base,
                    &c.policy,
                    &c.packet
                ]
                .iter()
                .all(|v| !v.is_empty()),
                "Incomplete claim"
            );
            c.scope.validate()?;
        }
        if let Some(slot) = &self.integration {
            let c = self
                .claims
                .get(&slot.feature)
                .context("Orphan integration slot")?;
            ensure!(
                c.token == slot.token
                    && !slot.head.is_empty()
                    && !slot.target.is_empty()
                    && slot.evidence.is_object(),
                "Invalid integration slot"
            );
        }
        Ok(())
    }
    pub fn owned(&self, feature: &str, owner: &Owner) -> Result<&Claim> {
        let c = self.claims.get(feature).context("No such claim")?;
        ensure!(
            c.workspace == owner.workspace && c.actor == owner.actor && c.token == owner.token,
            "Owner/token mismatch; inspect status"
        );
        Ok(c)
    }

    /// Legacy transactions append one event per commit. Read overlapping
    /// windows backwards so each feature's newest transition wins.
    pub fn restore_completions(
        &mut self,
        mut ancestor: impl FnMut(usize) -> Result<State>,
    ) -> Result<()> {
        if self.completed.is_some() {
            return Ok(());
        }
        let mut latest = BTreeMap::new();
        let mut previous;
        let mut page = &*self;
        let mut depth = 0;
        loop {
            if let Some(index) = &page.completed {
                for id in index {
                    latest.entry(id.clone()).or_insert(true);
                }
                break;
            }
            for event in page.events.iter().rev() {
                let id = string(event, "feature")?;
                let operation = string(event, "operation")?;
                latest
                    .entry(id.to_owned())
                    .or_insert(operation == "complete");
            }
            if page.events.len() < EVENT_WINDOW {
                break;
            }
            depth += EVENT_WINDOW - 1;
            ensure!(depth <= 10_000, "Legacy ledger exceeds migration limit");
            let older = ancestor(depth)?;
            ensure!(
                older.events.last() == page.events.first(),
                "Discontinuous ledger history"
            );
            previous = older;
            page = &previous;
        }
        self.completed = Some(
            latest
                .into_iter()
                .filter_map(|(id, done)| done.then_some(id))
                .collect(),
        );
        Ok(())
    }

    fn record(&mut self, operation: &str, c: &Claim, note: Value, now: u64) {
        if let Some(index) = &mut self.completed {
            if operation == "complete" {
                index.insert(c.feature.clone());
            } else {
                index.remove(&c.feature);
            }
        }
        self.events.push(json!({"operation":operation,"feature":c.feature,"token":c.token,"actor":c.actor,"at":now,"note":note}));
        if self.events.len() > EVENT_WINDOW {
            self.events.drain(..self.events.len() - EVENT_WINDOW);
        }
    }
    pub fn reserve(
        &mut self,
        feature: &Value,
        prepared: &Prepared,
        mut claim: Claim,
        now: u64,
    ) -> Result<Claim> {
        let id = string(feature, "id")?;
        ensure!(
            !self.claims.contains_key(id),
            "Feature already claimed (including stale work)"
        );
        for c in self.claims.values() {
            ensure!(
                c.workspace != claim.workspace && c.branch != claim.branch,
                "Workspace or branch already owns work"
            );
            ensure!(
                !prepared.scope.conflicts(&c.scope),
                "Scope conflicts with {}",
                c.feature
            );
        }
        claim.feature = id.into();
        claim.issue = prepared.issue;
        claim.scope = prepared.scope.clone();
        claim.packet = packet(feature, prepared)?;
        claim.token = Uuid::new_v4().to_string();
        claim.updated = now;
        self.claims.insert(id.into(), claim.clone());
        self.record("claim", &claim, json!(""), now);
        Ok(claim)
    }
    pub fn change(&mut self, request: &Change<'_>) -> Result<Claim> {
        let Change {
            operation,
            feature,
            owner,
            now,
            note,
            stale,
            previous,
            branch,
            scope,
        } = request;
        let mut c = if *operation == "recover" {
            let mut c = self.claims.get(*feature).context("No such claim")?.clone();
            ensure!(
                c.token == *previous && now.saturating_sub(c.updated) > *stale && !note.is_empty(),
                "Recovery requires stale claim, exact previous token and inspection note"
            );
            ensure!(c.branch == *branch, "Recover from the preserved branch");
            ensure!(
                !self
                    .claims
                    .iter()
                    .any(|(id, c)| id != feature && c.workspace == owner.workspace),
                "Workspace owns another claim"
            );
            c.workspace = owner.workspace.clone();
            c.actor = owner.actor.clone();
            c.token = Uuid::new_v4().to_string();
            c
        } else {
            self.owned(feature, owner)?.clone()
        };
        ensure!(
            ["recover", "heartbeat", "release", "unintegrate", "expand"].contains(operation),
            "Unknown mutation"
        );
        if ["release", "unintegrate", "expand"].contains(operation) {
            ensure!(!note.is_empty(), "Audit/handoff note required");
        }
        if *operation == "expand" {
            let (name, scope) = scope.context("Reviewed scope required")?;
            scope.validate()?;
            let proposed = c.scope.union(scope);
            ensure!(
                !self
                    .claims
                    .values()
                    .any(|other| other.token != c.token && proposed.conflicts(&other.scope)),
                "Scope expansion conflicts"
            );
            c.scope = proposed;
            if !c.added_scopes.contains(&name.to_string()) {
                c.added_scopes.push(name.into());
            }
        }
        if *operation != "heartbeat"
            && self
                .integration
                .as_ref()
                .is_some_and(|s| s.feature == *feature)
        {
            self.integration = None;
        }
        c.updated = *now;
        if *operation == "release" {
            self.claims.remove(*feature);
        } else {
            self.claims.insert(feature.to_string(), c.clone());
        }
        self.record(operation, &c, json!(note), *now);
        Ok(c)
    }
    pub fn integrate(
        &mut self,
        feature: &Value,
        owner: &Owner,
        slot: Integration,
        now: u64,
    ) -> Result<Integration> {
        let mut c = self.owned(string(feature, "id")?, owner)?.clone();
        ensure!(
            self.integration
                .as_ref()
                .is_none_or(|s| s.token == owner.token),
            "Another candidate owns integration"
        );
        ensure!(
            slot.feature == c.feature && slot.token == c.token,
            "Integration identity mismatch"
        );
        validate_evidence(&slot.evidence, feature, &slot.head, &slot.target)?;
        c.updated = now;
        c.phase = "integrating".into();
        self.claims.insert(c.feature.clone(), c.clone());
        self.integration = Some(slot.clone());
        self.record("integrate", &c, json!(""), now);
        Ok(slot)
    }
    /// Trusted coordinator action after merge; never confers product acceptance.
    pub fn reconcile_merge(&mut self, features: &Features, pr: &Value, now: u64) -> Result<Value> {
        ensure!(
            pr["state"] == "MERGED"
                && pr["baseRefName"] == "main"
                && pr["isCrossRepository"] == false,
            "Expected merged same-repository PR to main"
        );
        let branch = string(pr, "headRefName")?;
        let merged = pr["mergedAtSeconds"]
            .as_u64()
            .context("Missing merge timestamp")?;
        ensure!(merged <= now, "Merge timestamp is in the future");
        string(pr, "headRefOid")?;
        string(pr, "url")?;
        let Some(c) = self.claims.values().find(|c| c.branch == branch).cloned() else {
            return Ok(json!({"mode":"no matching claim","pr":pr["url"]}));
        };
        // A late/replayed merge notification must not release a newer owner.
        ensure!(
            c.updated < merged,
            "Claim changed at or after merge; explicit owner reconciliation required"
        );
        let feature = features.get(&c.feature).context("Missing pinned feature")?;
        let slot = self.integration.clone().filter(|s| s.feature == c.feature);
        let completion = match &slot {
            Some(slot) => self.finish(
                feature,
                &Owner {
                    workspace: c.workspace.clone(),
                    actor: c.actor.clone(),
                    token: c.token.clone(),
                },
                &slot.evidence,
                pr,
                "Automatic post-merge completion",
                now,
            ),
            None => Err(anyhow::anyhow!("No reserved candidate")),
        };
        if let Ok(result) = completion {
            return Ok(result);
        }
        let reason = completion.unwrap_err().to_string();
        // Preserve the claim and evidence in history; release only coordination
        // ownership. Missing acceptance remains an explicit unfinished handoff.
        string(pr, "url")?;
        self.claims.remove(&c.feature);
        if slot.is_some() {
            self.integration = None;
        }
        self.record(
            "merged-incomplete",
            &c,
            json!({
                "pr":pr["url"], "head":pr["headRefOid"], "reason":reason,
                "claim":c, "integration":slot, "acceptance":"incomplete",
            }),
            now,
        );
        Ok(json!({"released":c.feature,"acceptance":"incomplete","reason":reason,"pr":pr["url"]}))
    }

    pub fn finish(
        &mut self,
        feature: &Value,
        owner: &Owner,
        evidence: &Value,
        pr: &Value,
        note: &str,
        now: u64,
    ) -> Result<Value> {
        let c = self.owned(string(feature, "id")?, owner)?.clone();
        let slot = self.integration.as_ref().context("No reserved candidate")?;
        ensure!(
            slot.token == c.token && !note.is_empty(),
            "Wrong integration owner or missing note"
        );
        validate_evidence(evidence, feature, &slot.head, &slot.target)?;
        let mut a = evidence.clone();
        let mut b = slot.evidence.clone();
        a.as_object_mut()
            .context("Invalid evidence")?
            .remove("successors");
        b.as_object_mut()
            .context("Invalid evidence")?
            .remove("successors");
        ensure!(a == b, "Acceptance evidence changed after integration");
        ensure!(
            pr["state"] == "MERGED"
                && pr["isCrossRepository"] == false
                && pr["baseRefName"] == "main"
                && pr["headRefName"] == c.branch
                && pr["headRefOid"] == slot.head,
            "PR does not prove exact candidate merged"
        );
        let url = format!("https://github.com/{REPOSITORY}/issues/{}", c.issue);
        ensure!(
            array(pr, "closingIssuesReferences")?
                .iter()
                .any(|i| i["url"] == url),
            "PR must close this feature issue"
        );
        string(pr, "url")?;
        self.integration = None;
        self.claims.remove(&c.feature);
        self.record(
            "complete",
            &c,
            json!({"note":note,"pr":pr["url"],"evidence":evidence}),
            now,
        );
        Ok(json!({"completed":c.feature,"pr":pr["url"]}))
    }
}
pub struct Change<'a> {
    pub operation: &'a str,
    pub feature: &'a str,
    pub owner: &'a Owner,
    pub now: u64,
    pub note: &'a str,
    pub stale: u64,
    pub previous: &'a str,
    pub branch: &'a str,
    pub scope: Option<(&'a str, &'a Scope)>,
}
pub fn validate_evidence(e: &Value, feature: &Value, head: &str, target: &str) -> Result<()> {
    ensure!(
        e["version"] == 1 && e["feature"] == feature["id"],
        "Wrong evidence identity/version"
    );
    ensure!(
        e["head"] == head && e["target"] == target,
        "Evidence is for different head/base"
    );
    let count = array(feature, "happy")?.len()
        + array(feature, "edge")?.len()
        + array(feature, "cross")?.len();
    let criteria = e["criteria"].as_object().context("Missing criteria")?;
    ensure!(
        criteria.len() == count,
        "Evidence must cover every acceptance criterion"
    );
    for n in 1..=count {
        let row = &e["criteria"][format!("AC-{n:02}")];
        ensure!(
            row["result"] == "pass",
            "Failed, missing or unexecuted acceptance evidence"
        );
        string(row, "evidence")?;
        string(row, "procedure")?;
    }
    string(&e["review"], "accepted_by")?;
    string(&e["review"], "url")?;
    array(e, "decisions")?;

    // Automatic reconciliation has only the packet stored at integration.
    let successors = e["successors"]
        .as_object()
        .context("Missing successor handoffs")?;
    let required = names(&feature["handoff"], "direct_successors")?;
    for id in &required {
        let row = successors
            .get(id)
            .with_context(|| format!("Missing successor handoff for {id}"))?;
        for key in ["artifact_url", "revision", "handoff_url"] {
            string(row, key).with_context(|| format!("Invalid handoff for {id}"))?;
        }
        array(row, "remaining_blockers").with_context(|| format!("Invalid handoff for {id}"))?;
    }
    ensure!(
        successors.len() == required.len(),
        "Unexpected successor handoff"
    );
    Ok(())
}
pub fn check_receipts(slot: &Integration, prepared: &Prepared) -> Result<()> {
    ensure!(
        slot.checks.len() == prepared.checks.len(),
        "Missing configured verification receipts"
    );
    for (receipt, command) in slot.checks.iter().zip(&prepared.checks) {
        ensure!(
            &receipt.command == command
                && receipt.result == "pass"
                && !receipt.output_digest.is_empty(),
            "Invalid verification receipt"
        );
    }
    Ok(())
}
pub trait Store {
    fn read(&self) -> Result<(Option<String>, State)>;
    fn cas(&self, parent: Option<&str>, state: &State) -> Result<bool>;
}
pub fn transact<T>(
    store: &impl Store,
    mut action: impl FnMut(&mut State) -> Result<T>,
) -> Result<T> {
    for _ in 0..5 {
        let (parent, mut state) = store.read()?;
        state.validate()?;
        let before = serde_json::to_value(&state)?;
        let result = action(&mut state)?;
        state.validate()?;
        if serde_json::to_value(&state)? == before {
            return Ok(result);
        }
        if store.cas(parent.as_deref(), &state)? {
            return Ok(result);
        }
    }
    bail!("Concurrent ledger updates; retry from fresh state")
}
