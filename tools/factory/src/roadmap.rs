// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Validate roadmap data and handoffs without executing code from the inspected tree.
use crate::model::{array, names, string};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

fn checked_path(root: &Path, path: &Path) -> Result<PathBuf> {
    let resolved = path
        .canonicalize()
        .with_context(|| format!("Missing path {}", path.display()))?;
    ensure!(
        resolved.starts_with(root),
        "Path escapes repository: {}",
        path.display()
    );
    for part in path.ancestors().take_while(|p| *p != root) {
        ensure!(
            !fs::symlink_metadata(part)?.file_type().is_symlink(),
            "Symlink in validation input: {}",
            part.display()
        );
    }
    Ok(resolved)
}
fn read(root: &Path, path: &Path) -> Result<String> {
    let path = checked_path(root, path)?;
    ensure!(
        fs::metadata(&path)?.len() <= 16 * 1024 * 1024,
        "Validation input exceeds 16 MiB: {}",
        path.display()
    );
    fs::read_to_string(&path).with_context(|| format!("Cannot read {}", path.display()))
}
fn visit<'a>(
    id: &'a str,
    features: &'a BTreeMap<String, Value>,
    active: &mut BTreeSet<&'a str>,
    done: &mut BTreeSet<&'a str>,
) -> Result<()> {
    ensure!(!active.contains(id), "Dependency cycle at {id}");
    if done.contains(id) {
        return Ok(());
    }
    let feature = features
        .get(id)
        .with_context(|| format!("Missing dependency {id}"))?;
    active.insert(id);
    for dependency in array(feature, "deps")? {
        visit(
            dependency.as_str().context("Invalid dependency ID")?,
            features,
            active,
            done,
        )?;
    }
    active.remove(id);
    done.insert(id);
    Ok(())
}
fn markdown_files(root: &Path, directory: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    checked_path(root, directory)?;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        ensure!(
            !entry.file_type()?.is_symlink(),
            "Symlink in roadmap: {}",
            entry.path().display()
        );
        if entry.file_type()?.is_dir() {
            markdown_files(root, &entry.path(), out)?;
        } else if entry.path().extension().is_some_and(|e| e == "md") {
            out.push(entry.path());
        }
    }
    Ok(())
}
pub fn validate(repository: &Path) -> Result<Value> {
    let root = repository
        .canonicalize()
        .context("Repository root unavailable")?;
    let directory = root.join("docs/alpha");
    let data: Value = serde_json::from_str(&read(&root, &directory.join("roadmap.json"))?)?;
    let mut features = BTreeMap::new();
    for feature in array(&data, "features")? {
        let id = string(feature, "id")?;
        ensure!(
            id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'),
            "Invalid feature ID {id}"
        );
        ensure!(
            features.insert(id.to_owned(), feature.clone()).is_none(),
            "Duplicate feature ID {id}"
        );
    }
    ensure!(!features.is_empty(), "Empty feature manifest");
    let mut active = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut criteria = BTreeMap::new();
    for (id, feature) in &features {
        visit(id, &features, &mut active, &mut done)?;
        let text = read(&root, &directory.join("features").join(format!("{id}.md")))?;
        let headings: BTreeSet<_> = text
            .lines()
            .filter_map(|line| {
                line.strip_prefix("## ")
                    .or_else(|| line.strip_prefix("### "))
            })
            .collect();
        for heading in [
            "Outcome",
            "Context",
            "Moat contribution",
            "Scope",
            "Acceptance Criteria",
            "Happy paths",
            "Edge cases / unhappy paths",
            "Cross-cutting requirements",
            "Delivery boundary",
            "Verification",
            "Out of scope",
            "Linked dependencies",
            "Agent handoff",
        ] {
            ensure!(
                headings.contains(heading),
                "{id}: missing section {heading}"
            );
        }
        let count = array(feature, "happy")?.len()
            + array(feature, "edge")?.len()
            + array(feature, "cross")?.len();
        let expected: Vec<_> = (1..=count).map(|n| format!("AC-{n:02}")).collect();
        let actual: Vec<_> = text
            .split("**AC-")
            .skip(1)
            .filter_map(|part| {
                let (number, _) = part.split_once(':')?;
                (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| format!("AC-{number}"))
            })
            .collect();
        ensure!(actual == expected, "{id}: acceptance criteria mismatch");
        criteria.insert(id.clone(), expected.into_iter().collect::<BTreeSet<_>>());
        for field in ["inputs", "outputs", "ownership"] {
            string(&feature["delivery"], field)
                .with_context(|| format!("{id}: delivery boundary"))?;
        }
    }
    for (id, feature) in &features {
        let h = &feature["handoff"];
        let state = string(h, "state")?;
        ensure!(
            ["ready", "blocked"].contains(&state),
            "{id}: invalid handoff state"
        );
        let artifacts = array(h, "prerequisite_artifacts")?;
        let dependencies: BTreeSet<_> = artifacts
            .iter()
            .map(|a| string(a, "feature").map(str::to_owned))
            .collect::<Result<_>>()?;
        ensure!(
            dependencies.len() == artifacts.len() && dependencies == names(feature, "deps")?,
            "{id}: prerequisite coverage mismatch"
        );
        let mut successors = BTreeSet::new();
        for (other, f) in &features {
            if names(f, "deps")?.contains(id) {
                successors.insert(other.clone());
            }
        }
        ensure!(
            names(h, "direct_successors")? == successors,
            "{id}: direct successor mismatch"
        );
        let blockers = array(h, "blockers")?;
        if state == "ready" {
            ensure!(blockers.is_empty(), "{id}: Ready handoff has blockers");
            for field in ["deliverables", "steps", "examples", "verification_commands"] {
                ensure!(!array(h, field)?.is_empty(), "{id}: missing {field}");
            }
            for field in ["decision_limits", "successor_handoff"] {
                string(h, field)?;
            }
            for artifact in artifacts {
                ensure!(
                    artifact["accepted"] == true,
                    "{id}: unaccepted prerequisite"
                );
                string(artifact, "revision")?;
                string(artifact, "artifact_url")?;
            }
        } else {
            ensure!(!blockers.is_empty(), "{id}: blocked handoff needs blockers");
        }
    }
    let coverage: Value = serde_json::from_str(&read(&root, &directory.join("coverage.json"))?)?;
    let requirements = array(&coverage, "requirements")?;
    let mut ids = BTreeSet::new();
    for requirement in requirements {
        let id = string(requirement, "id")?;
        ensure!(ids.insert(id), "Duplicate requirement {id}");
        let references = array(requirement, "coverage")?;
        ensure!(!references.is_empty(), "{id}: empty coverage");
        for reference in references {
            let feature = string(reference, "feature")?;
            let expected = criteria
                .get(feature)
                .context("Coverage references unknown feature")?;
            ensure!(
                names(reference, "criteria")?.is_subset(expected),
                "{id}: unknown acceptance criterion"
            );
        }
    }
    let mut documents = Vec::new();
    markdown_files(&root, &directory, &mut documents)?;
    for path in documents {
        let text = read(&root, &path)?;
        for part in text.split("](").skip(1) {
            let Some((link, _)) = part.split_once(')') else {
                continue;
            };
            if !link.contains("://") && !link.starts_with('#') {
                let relative = link.split('#').next().context("Invalid local link")?;
                checked_path(
                    &root,
                    &path
                        .parent()
                        .context("Missing document parent")?
                        .join(relative),
                )
                .with_context(|| format!("Broken local link in {}: {link}", path.display()))?;
            }
        }
    }
    Ok(
        json!({"features":features.len(),"criteria":criteria.values().map(BTreeSet::len).sum::<usize>(),"requirements":requirements.len(),"validated":["dependency DAG","delivery boundaries","handoffs","coverage","local links"]}),
    )
}
