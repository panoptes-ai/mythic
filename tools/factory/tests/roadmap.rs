// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use anyhow::Result;
use mythic_factory::{
    git::{Repo, execute},
    roadmap,
};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn copy(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target.join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), target.join(entry.file_name()))?;
        }
    }
    Ok(())
}
fn fixture() -> Result<tempfile::TempDir> {
    let temp = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs"),
        &temp.path().join("docs"),
    )?;
    Ok(temp)
}
fn edit(root: &Path, file: &str, change: impl FnOnce(&mut Value)) -> Result<()> {
    let path = root.join("docs/alpha").join(file);
    let mut value: Value = serde_json::from_slice(&fs::read(&path)?)?;
    change(&mut value);
    fs::write(path, serde_json::to_vec_pretty(&value)?)?;
    Ok(())
}
fn denied(root: &Path, expected: &str) {
    let message = format!("{:#}", roadmap::validate(root).unwrap_err());
    assert!(
        message.contains(expected),
        "expected {expected}, got {message}"
    );
}
#[test]
fn actual_roadmap_and_cli_validate_without_git_or_authentication() -> Result<()> {
    let temp = fixture()?;
    let result = roadmap::validate(temp.path())?;
    assert_eq!(result["features"], 56);
    assert_eq!(result["criteria"], 378);
    assert_eq!(result["requirements"], 26);
    let output = Command::new(env!("CARGO_BIN_EXE_mythic-factory"))
        .args(["validate-roadmap", "--root", temp.path().to_str().unwrap()])
        .current_dir(temp.path())
        .env_remove("GH_TOKEN")
        .env_remove("GITHUB_TOKEN")
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(serde_json::from_slice::<Value>(&output.stdout)?, result);
    Ok(())
}
#[test]
fn duplicate_feature_and_missing_dependency_are_rejected() -> Result<()> {
    let temp = fixture()?;
    edit(temp.path(), "roadmap.json", |v| {
        let duplicate = v["features"][0].clone();
        v["features"].as_array_mut().unwrap().push(duplicate);
    })?;
    denied(temp.path(), "Duplicate feature ID");
    edit(temp.path(), "roadmap.json", |v| {
        v["features"].as_array_mut().unwrap().pop();
        v["features"][0]["deps"] = json!(["MISSING"]);
    })?;
    denied(temp.path(), "Missing dependency");
    Ok(())
}
#[test]
fn dependency_cycle_is_rejected() -> Result<()> {
    let temp = fixture()?;
    edit(temp.path(), "roadmap.json", |v| {
        v["features"][0]["deps"] = json!(["UX-02"])
    })?;
    denied(temp.path(), "Dependency cycle");
    Ok(())
}
#[test]
fn missing_sections_and_wrong_criteria_are_rejected() -> Result<()> {
    let temp = fixture()?;
    let path = temp.path().join("docs/alpha/features/UX-01.md");
    let original = fs::read_to_string(&path)?;
    fs::write(&path, original.replace("## Outcome", "## Renamed"))?;
    denied(temp.path(), "missing section Outcome");
    fs::write(&path, original.replace("**AC-01:", "**AC-99:"))?;
    denied(temp.path(), "acceptance criteria mismatch");
    Ok(())
}
#[test]
fn pending_artifacts_cannot_be_promoted_to_ready() -> Result<()> {
    let temp = fixture()?;
    edit(temp.path(), "roadmap.json", |v| {
        let ready = v["features"][0]["handoff"].clone();
        let h = &mut v["features"][1]["handoff"];
        h["state"] = json!("ready");
        h["blockers"] = json!([]);
        // The live roadmap may already have accepted this prerequisite.
        h["prerequisite_artifacts"][0]["accepted"] = json!(false);
        for key in [
            "deliverables",
            "steps",
            "examples",
            "verification_commands",
            "decision_limits",
            "successor_handoff",
        ] {
            h[key] = ready[key].clone();
        }
    })?;
    denied(temp.path(), "unaccepted prerequisite");
    Ok(())
}
#[test]
fn delivery_successors_and_blockers_are_required() -> Result<()> {
    let temp = fixture()?;
    edit(temp.path(), "roadmap.json", |v| {
        v["features"][0]["delivery"]["ownership"] = json!("")
    })?;
    denied(temp.path(), "delivery boundary");
    edit(temp.path(), "roadmap.json", |v| {
        v["features"][0]["delivery"]["ownership"] = json!("owned");
        v["features"][0]["handoff"]["direct_successors"] = json!([]);
    })?;
    denied(temp.path(), "direct successor mismatch");
    let temp = fixture()?;
    edit(temp.path(), "roadmap.json", |v| {
        let handoff = &mut v["features"][1]["handoff"];
        handoff["state"] = json!("blocked");
        handoff["blockers"] = json!([]);
    })?;
    denied(temp.path(), "blocked handoff needs blockers");
    Ok(())
}
#[test]
fn requirement_coverage_is_validated() -> Result<()> {
    let temp = fixture()?;
    edit(temp.path(), "coverage.json", |v| {
        v["requirements"][0]["coverage"][0]["criteria"] = json!(["AC-999"])
    })?;
    denied(temp.path(), "unknown acceptance criterion");
    edit(temp.path(), "coverage.json", |v| {
        v["requirements"][0]["coverage"] = json!([])
    })?;
    denied(temp.path(), "empty coverage");
    Ok(())
}
#[test]
fn broken_and_escaping_links_are_rejected() -> Result<()> {
    let temp = fixture()?;
    let path = temp.path().join("docs/alpha/link-test.md");
    fs::write(&path, "[missing](does-not-exist.md)")?;
    denied(temp.path(), "Broken local link");
    fs::write(&path, "[outside](/etc/hosts)")?;
    denied(temp.path(), "Path escapes repository");
    Ok(())
}
#[cfg(unix)]
#[test]
fn symlinked_validation_input_is_rejected() -> Result<()> {
    use std::os::unix::fs::symlink;
    let temp = fixture()?;
    let path = temp.path().join("docs/alpha/roadmap.json");
    let real = temp.path().join("roadmap.json");
    fs::rename(&path, &real)?;
    symlink(&real, &path)?;
    denied(temp.path(), "Symlink");
    Ok(())
}
#[test]
fn integration_executes_accepted_validator_not_candidate_code() -> Result<()> {
    let temp = tempfile::tempdir()?;
    execute(temp.path(), "git", &["init"], None)?;
    let repo = Repo {
        root: temp.path().to_owned(),
        remote: "origin".into(),
    };
    repo.git(&["config", "user.email", "factory-test@example.invalid"])?;
    repo.git(&["config", "user.name", "Factory test"])?;
    repo.git(&["config", "core.hooksPath", "/dev/null"])?;
    fs::create_dir_all(temp.path().join("tools/factory/src"))?;
    fs::write(
        temp.path().join("tools/factory/Cargo.toml"),
        "[package]\nname = \"mythic-factory\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[workspace]\n",
    )?;
    fs::write(
        temp.path().join("tools/factory/Cargo.lock"),
        "version = 4\n[[package]]\nname = \"mythic-factory\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(
        temp.path().join("tools/factory/src/main.rs"),
        r#"fn main() {
        let root = std::env::args().nth(3).unwrap();
        if std::fs::read_to_string(std::path::Path::new(&root).join("signal")).unwrap() != "GOOD" {
            eprintln!("accepted validator rejected bad data"); std::process::exit(1);
        }
    }"#,
    )?;
    fs::write(temp.path().join("signal"), "GOOD")?;
    repo.git(&["add", "."])?;
    repo.git(&["commit", "-m", "accepted validator"])?;
    let target = repo.git(&["rev-parse", "HEAD"])?;
    fs::write(
        temp.path().join("tools/factory/src/main.rs"),
        "fn main() { panic!(\"candidate validator must never execute\"); }",
    )?;
    repo.git(&["add", "."])?;
    repo.git(&["commit", "-m", "proposed validator"])?;
    repo.verify_roadmap(&repo.git(&["rev-parse", "HEAD"])?, &target)?;
    fs::write(temp.path().join("signal"), "BAD")?;
    repo.git(&["add", "."])?;
    repo.git(&["commit", "-m", "bad candidate data"])?;
    assert!(
        format!(
            "{:#}",
            repo.verify_roadmap(&repo.git(&["rev-parse", "HEAD"])?, &target)
                .unwrap_err()
        )
        .contains("accepted validator rejected bad data")
    );
    Ok(())
}
