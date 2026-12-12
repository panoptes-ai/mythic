// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

use crate::{git::Repo, model::*};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Update {
    pub issue: u64,
    pub from: Option<String>,
    pub to: &'static str,
    #[serde(skip)]
    item: String,
}

pub fn plan(
    policy: &Policy,
    features: &Features,
    state: &State,
    rows: &BTreeMap<u64, Value>,
) -> Result<Vec<Update>> {
    let completed = state
        .completed
        .as_ref()
        .context("Missing completion history")?;
    let mut updates = Vec::new();
    let mut items = BTreeSet::new();
    for (id, feature) in features {
        let scope = policy.features.get(id);
        let Some(&issue) = scope
            .map(|p| &p.issue)
            .or_else(|| policy.backlog_issues.get(id))
        else {
            continue;
        };
        let row = rows
            .get(&issue)
            .with_context(|| format!("Missing Project issue #{issue}"))?;
        if row["archived"] == true {
            continue;
        }
        validate_issue(id, row).with_context(|| format!("Unexpected identity for #{issue}"))?;
        let item = string(row, "item")?;
        ensure!(items.insert(item), "Duplicate Project item");
        ensure!(
            matches!(row["state"].as_str(), Some("OPEN" | "CLOSED")),
            "Unknown issue state"
        );
        let to = if let Some(claim) = state.claims.get(id) {
            ensure!(claim.issue == issue, "Claim issue changed");
            if state.integration.as_ref().is_some_and(|s| s.feature == *id) {
                "In review"
            } else {
                "In progress"
            }
        } else if completed.contains(id) {
            "Done"
        } else if row["state"] == "OPEN"
            && validate_handoff(feature).is_ok()
            && scope.is_some_and(|p| !state.claims.values().any(|c| p.scope.conflicts(&c.scope)))
        {
            "Ready"
        } else {
            "Backlog"
        };
        let from = row["status"].as_str();
        if from != Some(to) {
            updates.push(Update {
                issue,
                from: from.map(str::to_owned),
                to,
                item: item.to_owned(),
            });
        }
    }
    Ok(updates)
}

const FIELD: &str = r#"query($number:Int!) {
  organization(login:"panoptes-ai") { projectV2(number:$number) {
    id field(name:"Status") { ... on ProjectV2SingleSelectField { id options { id name } } }
  } }
}"#;
const SET_STATUS: &str = r#"mutation($project:ID!, $item:ID!, $field:ID!, $option:String!) {
  updateProjectV2ItemFieldValue(input:{
    projectId:$project, itemId:$item, fieldId:$field, value:{singleSelectOptionId:$option}
  }) { projectV2Item { id } }
}"#;

impl Repo {
    // Recheck both remote refs immediately before each effect. No Project write
    // participates in the ledger CAS or can roll back a successful transition.
    fn check_snapshot(&self, main: &str, ledger: &str) -> Result<()> {
        let refs = self.git(&["ls-remote", &self.remote, "refs/heads/main", LEDGER])?;
        let main_ref = format!("{main}\trefs/heads/main");
        let ledger_ref = format!("{ledger}\t{LEDGER}");
        ensure!(
            refs.lines().any(|l| l == main_ref) && refs.lines().any(|l| l == ledger_ref),
            "Factory changed during Project sync; retry"
        );
        Ok(())
    }

    pub fn sync_project(&self, apply: bool) -> Result<Value> {
        let main = self.target()?;
        let (policy, features) = self.policy(&main)?;
        let (ledger, state) = self.read()?;
        let ledger = ledger.context("Cannot sync without the coordination ledger")?;
        let read_plan = || plan(&policy, &features, &state, &self.project(&policy)?);
        let changes = read_plan()?;
        if apply && !changes.is_empty() {
            let response = self.gh(&[
                "api",
                "graphql",
                "-f",
                &format!("query={FIELD}"),
                "-F",
                &format!("number={}", policy.project),
            ])?;
            ensure!(
                response.get("errors").is_none(),
                "Incomplete Project configuration"
            );
            let project = &response["data"]["organization"]["projectV2"];
            let field = &project["field"];
            let mut options = BTreeMap::new();
            for option in array(field, "options")? {
                ensure!(
                    options
                        .insert(string(option, "name")?, string(option, "id")?)
                        .is_none(),
                    "Duplicate Project status"
                );
            }
            ensure!(
                changes.iter().all(|c| options.contains_key(c.to)),
                "Missing Project status"
            );
            for change in &changes {
                // The issue mirror can veto a Ready write, never authorize one.
                if change.to == "Ready" {
                    let ready = self.gh(&[
                        "issue",
                        "view",
                        &change.issue.to_string(),
                        "--repo",
                        REPOSITORY,
                        "--json",
                        "body",
                        "--jq",
                        r#".body | split("\n") | any(startswith("**Readiness:** ready ·"))"#,
                    ])?;
                    ensure!(
                        ready == true,
                        "Refresh the Ready handoff on #{} before pickup",
                        change.issue
                    );
                }
                // Reload issue state too: it may have closed or been archived since planning.
                ensure!(
                    read_plan()?.contains(change),
                    "Project changed during sync; retry"
                );
                self.check_snapshot(&main, &ledger)?;
                let result = self
                    .gh(&[
                        "api",
                        "graphql",
                        "-f",
                        &format!("query={SET_STATUS}"),
                        "-f",
                        &format!("project={}", string(project, "id")?),
                        "-f",
                        &format!("field={}", string(field, "id")?),
                        "-f",
                        &format!("item={}", change.item),
                        "-f",
                        &format!("option={}", options[change.to]),
                    ])
                    .with_context(|| format!("Cannot update Project issue #{}", change.issue))?;
                ensure!(
                    result.get("errors").is_none()
                        && result["data"]["updateProjectV2ItemFieldValue"]["projectV2Item"]["id"]
                            == change.item,
                    "Project did not confirm update of #{}",
                    change.issue
                );
            }
            ensure!(read_plan()?.is_empty(), "Project drift remains; retry");
            self.check_snapshot(&main, &ledger)?;
        }
        Ok(json!({"main":main, "ledger":ledger, "apply":apply, "changes":changes}))
    }
}
