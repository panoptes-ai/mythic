// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use crate::{git::Repo, model::*};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const QUERY: &str = r#"query($owner:String!,$number:Int!,$cursor:String) {
 organization(login:$owner) { projectV2(number:$number) {
  items(first:100,after:$cursor,archivedStates:[ARCHIVED,NOT_ARCHIVED]) {
   pageInfo { hasNextPage endCursor }
   nodes {
    id isArchived
    fieldValueByName(name:"Status") { ... on ProjectV2ItemFieldSingleSelectValue { name } }
    content { ... on Issue {
     number title state repository { nameWithOwner }
     labels(first:100) { nodes { name } pageInfo { hasNextPage } }
    } }
   }
  }
 } }
}"#;

pub fn project_pages(
    mut fetch: impl FnMut(Option<&str>) -> Result<Value>,
) -> Result<BTreeMap<u64, Value>> {
    let (mut rows, mut seen) = (BTreeMap::new(), BTreeSet::new());
    let mut cursor: Option<String> = None;
    loop {
        ensure!(seen.len() < 20, "Project exceeds page limit");
        let response = fetch(cursor.as_deref())?;
        ensure!(
            response
                .get("errors")
                .is_none_or(|v| v.as_array().is_some_and(Vec::is_empty)),
            "Incomplete GitHub response"
        );
        let page = &response["data"]["organization"]["projectV2"]["items"];
        for item in array(page, "nodes")? {
            let issue = &item["content"];
            if issue["repository"]["nameWithOwner"] != REPOSITORY {
                continue;
            }
            ensure!(
                issue["labels"]["pageInfo"]["hasNextPage"] == false,
                "Truncated issue labels"
            );
            let number = issue["number"].as_u64().context("Missing issue identity")?;
            ensure!(!rows.contains_key(&number), "Duplicate project issue");
            ensure!(item["isArchived"].is_boolean(), "Missing archival status");
            let labels: Vec<_> = array(&issue["labels"], "nodes")?
                .iter()
                .map(|l| string(l, "name").map(str::to_owned))
                .collect::<Result<_>>()?;
            rows.insert(
                number,
                json!({
                    "item": item["id"],
                    "state": string(issue, "state")?,
                    "title": string(issue, "title")?,
                    "archived": item["isArchived"],
                    "status": item["fieldValueByName"]["name"],
                    "labels": labels
                }),
            );
        }
        let more = page["pageInfo"]["hasNextPage"]
            .as_bool()
            .context("Missing pagination state")?;
        if !more {
            return Ok(rows);
        }
        let next = string(&page["pageInfo"], "endCursor")?.to_owned();
        ensure!(seen.insert(next.clone()), "Invalid project pagination");
        cursor = Some(next);
    }
}
impl Repo {
    pub fn gh(&self, args: &[&str]) -> Result<Value> {
        Ok(serde_json::from_str(&self.run("gh", args)?)?)
    }
    pub fn project(&self, policy: &Policy) -> Result<BTreeMap<u64, Value>> {
        project_pages(|cursor| {
            let query = format!("query={QUERY}");
            let number = format!("number={}", policy.project);
            let mut args = vec![
                "api",
                "graphql",
                "-f",
                &query,
                "-f",
                "owner=panoptes-ai",
                "-F",
                &number,
            ];
            let cursor = cursor.map(|c| format!("cursor={c}"));
            if let Some(cursor) = &cursor {
                args.extend(["-f", cursor]);
            }
            self.gh(&args)
        })
    }
    pub fn pr(&self, number: u64) -> Result<Value> {
        ensure!(number > 0, "--pr is required");
        self.gh(&["pr","view",&number.to_string(),"--repo",REPOSITORY,"--json","state,headRefOid,headRefName,baseRefName,isCrossRepository,labels,closingIssuesReferences,url,mergedAt","--jq",". + {mergedAtSeconds: (if .mergedAt then (.mergedAt | fromdateiso8601) else null end)}"])
    }
    pub fn check_pr(&self, number: u64, expected_head: &str, now: u64) -> Result<Value> {
        let pr = self.pr(number)?;
        let target = self.target()?;
        let (policy, features) = self.policy(&target)?;
        let head = string(&pr, "headRefOid")?;
        ensure!(
            expected_head.is_empty() || expected_head == head,
            "PR head changed while checking"
        );
        self.git(&[
            "fetch",
            "--quiet",
            "--no-write-fetch-head",
            &self.remote,
            head,
        ])?;
        self.git(&["merge-base", "--is-ancestor", &target, head])?;
        let paths = self.paths(&target, head)?;
        let (_, state) = self.read()?;
        check(&state, &policy, &features, &pr, &paths, &target, now)
    }
}
pub fn check(
    state: &State,
    policy: &Policy,
    features: &Features,
    pr: &Value,
    paths: &[String],
    target: &str,
    now: u64,
) -> Result<Value> {
    ensure!(
        pr["state"] == "OPEN" && pr["baseRefName"] == "main" && pr["isCrossRepository"] == false,
        "Expected open same-repository PR to main"
    );
    let head = string(pr, "headRefOid")?;
    ensure!(!paths.is_empty(), "Empty candidate");
    if array(pr, "labels")?
        .iter()
        .any(|l| l["name"] == "factory:maintenance")
    {
        ensure!(
            paths.iter().all(|p| permits(p, &policy.maintenance_paths)),
            "Maintenance contains unapproved paths"
        );
        // Do not allow maintenance to silently overlap a feature's metadata reservation.
        ensure!(
            !state
                .claims
                .values()
                .any(|c| paths.iter().any(|p| permits(p, &c.scope.paths))),
            "Maintenance overlaps an active reservation"
        );
        return Ok(json!({"head":head,"mode":"explicit maintenance; not feature completion"}));
    }
    let slot = state
        .integration
        .as_ref()
        .context("Missing integration reservation")?;
    ensure!(
        slot.head == head && slot.target == target,
        "Missing reservation for exact head and current main"
    );
    let c = state.claims.get(&slot.feature).context("Missing claim")?;
    ensure!(
        slot.token == c.token
            && pr["headRefName"] == c.branch
            && now.saturating_sub(c.updated) <= policy.stale_seconds,
        "Wrong branch, token or stale owner"
    );
    current_reservation(c, policy, features)?;
    ensure!(
        paths.iter().all(|p| permits(p, &c.scope.paths)),
        "Unreserved changed paths"
    );
    validate_evidence(&slot.evidence, &features[&c.feature], head, target, false)?;
    check_receipts(slot, &policy.features[&c.feature])?;
    Ok(json!({"head":head,"mode":"reserved feature","feature":c.feature}))
}
