// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use crate::{git::Repo, model::*};
use anyhow::{Context, Result, bail, ensure};
use clap::{Parser, ValueEnum};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
pub enum Operation {
    ValidateRoadmap,
    Status,
    SyncProject,
    Check,
    Claim,
    Heartbeat,
    Release,
    Recover,
    Expand,
    Integrate,
    Unintegrate,
    Complete,
    ReconcileMerge,
}
#[derive(Parser, Debug)]
#[command(version, about = "Cooperative Mythic bootstrap coordinator")]
pub struct Args {
    #[arg(value_enum)]
    pub operation: Operation,
    /// Write proposed changes for sync-project (default: preview only).
    #[arg(long)]
    pub apply: bool,
    #[arg(long, default_value = "")]
    pub feature: String,
    #[arg(long, default_value = "")]
    pub token: String,
    #[arg(long, default_value = "")]
    pub previous: String,
    #[arg(long, default_value = "")]
    pub note: String,
    #[arg(long, default_value = "")]
    pub scope: String,
    #[arg(long)]
    pub evidence: Option<PathBuf>,
    #[arg(long, default_value_t = 0)]
    pub pr: u64,
    #[arg(long, default_value = "")]
    pub head: String,
    /// Repository tree to validate; only used by validate-roadmap.
    #[arg(long, default_value = ".")]
    pub root: PathBuf,
}
pub fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}
pub fn run(repo: &Repo, args: Args) -> Result<Value> {
    ensure!(
        args.note.chars().count() <= 2000,
        "Keep notes under 2000 characters; never include secrets"
    );
    ensure!(
        repo.gh(&["repo", "view", "--json", "nameWithOwner"])?["nameWithOwner"] == REPOSITORY,
        "Wrong repository"
    );
    if args.operation == Operation::SyncProject {
        return repo.sync_project(args.apply);
    }
    ensure!(!args.apply, "--apply requires sync-project");
    if args.operation == Operation::Check {
        return repo.check_pr(args.pr, &args.head, now()?);
    }
    if args.operation == Operation::Status {
        let revision = repo.target()?;
        let (policy, features) = repo.policy(&revision)?;
        let (sha, state) = repo.read()?;
        let rows = repo.project(&policy)?;
        let mut report = Vec::new();
        for (id, feature) in &features {
            let prepared = policy.features.get(id);
            let mut reasons = prepared
                .map(|p| readiness(feature, p, &rows))
                .unwrap_or_else(|| vec!["No reviewed factory scope".into()]);
            if state.claims.contains_key(id) {
                reasons.push("Claimed (stale claims remain reserved)".into());
            }
            if prepared.is_some_and(|p| state.claims.values().any(|c| p.scope.conflicts(&c.scope)))
            {
                reasons.push("Reserved scope conflict".into());
            }
            report.push(json!({"feature":id,"pickup_ready":reasons.is_empty(),"blockers":reasons}));
        }
        let mut value = serde_json::to_value(state)?;
        value["policy"] = json!(revision);
        value["ledger"] = json!(sha);
        value["features"] = json!(report);
        return Ok(value);
    }
    if args.operation == Operation::ReconcileMerge {
        return transact(repo, |state| {
            // Reload the PR and pinned contract on each CAS attempt.
            let pr = repo.pr(args.pr)?;
            let branch = string(&pr, "headRefName")?;
            let feature = state
                .claims
                .values()
                .find(|c| c.branch == branch)
                .map(|c| (c.feature.clone(), c.policy.clone()));
            let features = match feature {
                Some((_, revision)) => repo.policy(&revision)?.1,
                None => Features::new(),
            };
            state.reconcile_merge(&features, &pr, now()?)
        });
    }
    let identity = repo.identity()?;
    let actor = string(&repo.gh(&["api", "user"])?, "login")?.to_owned();
    let branch = repo.git(&["branch", "--show-current"])?;
    let head = repo.git(&["rev-parse", "HEAD"])?;
    ensure!(
        !branch.is_empty() && branch != "main" && branch != "factory/coordination",
        "Use an isolated implementation branch/worktree"
    );
    let owner = Owner {
        workspace: identity.clone(),
        actor: actor.clone(),
        token: args.token.clone(),
    };
    if args.operation == Operation::Claim {
        ensure!(
            repo.git(&["status", "--porcelain"])?.is_empty(),
            "Preserve local changes before claiming"
        );
        return transact(repo, |state| {
            // Reload policy and all scheduling input after every lost CAS.
            let revision = repo.target()?;
            ensure!(
                revision == head
                    && repo.git(&["rev-parse", "HEAD"])? == head
                    && repo.git(&["branch", "--show-current"])? == branch
                    && repo.git(&["status", "--porcelain"])?.is_empty(),
                "New claim must start at clean current main; refresh your independent branch/worktree"
            );
            let (policy, features) = repo.policy(&revision)?;
            let rows = repo.project(&policy)?;
            for (id, prepared) in &policy.features {
                if !args.feature.is_empty() && args.feature != *id {
                    continue;
                }
                let reasons = readiness(&features[id], prepared, &rows);
                if !reasons.is_empty() {
                    if !args.feature.is_empty() {
                        bail!("{}", reasons.join("; "));
                    }
                    continue;
                }
                let claim = Claim {
                    feature: id.clone(),
                    issue: prepared.issue,
                    scope: prepared.scope.clone(),
                    workspace: identity.clone(),
                    actor: actor.clone(),
                    token: String::new(),
                    branch: branch.clone(),
                    base: head.clone(),
                    policy: revision.clone(),
                    packet: String::new(),
                    updated: 0,
                    phase: "implementing".into(),
                    added_scopes: vec![],
                };
                match state.reserve(&features[id], prepared, claim, now()?) {
                    Ok(claim) => return Ok(serde_json::to_value(claim)?),
                    Err(e) if !args.feature.is_empty() => return Err(e),
                    Err(_) => continue,
                }
            }
            bail!("No eligible independent Ready feature")
        });
    }
    ensure!(!args.feature.is_empty(), "--feature is required");
    let (_, state) = repo.read()?;
    let claim = state.claims.get(&args.feature).context("No such claim")?;
    let (policy, features) = repo.policy(&claim.policy)?;
    if args.operation != Operation::Recover {
        state.owned(&args.feature, &owner)?;
    }
    let feature = features
        .get(&args.feature)
        .context("Feature missing from pinned policy")?;
    if matches!(args.operation, Operation::Integrate | Operation::Complete) {
        let path = args.evidence.as_ref().context("--evidence is required")?;
        let evidence: Value = serde_json::from_slice(&std::fs::read(path)?)?;
        if args.operation == Operation::Complete {
            ensure!(
                args.pr > 0 && !args.note.is_empty(),
                "Completion requires --pr and --note"
            );
            return transact(repo, |s| {
                s.owned(&args.feature, &owner)?;
                let pr = repo.pr(args.pr)?;
                s.finish(feature, &owner, &evidence, &pr, &args.note, now()?)
            });
        }
        let target = repo.target()?;
        let (current_policy, current_features) = repo.policy(&target)?;
        current_reservation(claim, &current_policy, &current_features)?;
        let candidate = repo.candidate(claim, &target)?;
        validate_evidence(&evidence, feature, &candidate, &target, false)?;
        let checks = repo.verify_commands(&current_policy.features[&args.feature].checks)?;
        repo.verify_roadmap(&candidate, &target)?;
        return transact(repo, |s| {
            let owner_claim = s.owned(&args.feature, &owner)?;
            ensure!(
                repo.target()? == target && repo.candidate(owner_claim, &target)? == candidate,
                "Integration inputs changed during verification"
            );
            current_reservation(owner_claim, &current_policy, &current_features)?;
            let slot = Integration {
                feature: args.feature.clone(),
                token: args.token.clone(),
                head: candidate.clone(),
                target: target.clone(),
                evidence: evidence.clone(),
                checks: checks.clone(),
            };
            Ok(serde_json::to_value(s.integrate(
                feature,
                &owner,
                slot,
                now()?,
            )?)?)
        });
    }
    let scope = if args.operation == Operation::Expand {
        Some((
            args.scope.as_str(),
            policy
                .additional_scopes
                .get(&args.scope)
                .context("Scope must be reviewed in pinned policy")?,
        ))
    } else {
        None
    };
    let operation = match args.operation {
        Operation::Recover => "recover",
        Operation::Heartbeat => "heartbeat",
        Operation::Release => "release",
        Operation::Unintegrate => "unintegrate",
        Operation::Expand => "expand",
        _ => bail!("Unknown operation"),
    };
    transact(repo, |s| {
        Ok(serde_json::to_value(s.change(&Change {
            operation,
            feature: &args.feature,
            owner: &owner,
            now: now()?,
            note: &args.note,
            stale: policy.stale_seconds,
            previous: &args.previous,
            branch: &branch,
            scope,
        })?)?)
    })
}
