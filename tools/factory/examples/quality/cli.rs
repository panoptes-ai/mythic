// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

//! Exercise the instrumented binaries against the repository's contract examples.
use anyhow::{Result, bail, ensure};
use serde_json::Value;
use std::{
    fs,
    io::{Seek, Write},
    path::Path,
    process::Command,
};

pub(super) fn verify(tool: &str, executable: &Path, profile: &Path) -> Result<()> {
    let command = || {
        let mut cmd = Command::new(executable);
        cmd.env_clear().env("LLVM_PROFILE_FILE", profile);
        cmd
    };
    match tool {
        "factory" => super::run(command().arg("validate-roadmap")),
        "execution-fixtures" => super::run(&mut command()),
        "mythic-migrate" => super::run(command().arg("transitions")),
        "format-fixtures" => {
            super::run(&mut command())?;
            reject_bad_fixtures(command)
        }
        "mythic-inspect" => {
            super::run(command().args(["inspect", "tools/mythic-inspect/examples/partial.json"]))?;
            inspect(command)
        }
        _ => bail!("missing CLI checks for {tool}"),
    }
}

fn reject_bad_fixtures(command: impl Fn() -> Command) -> Result<()> {
    let root = tempfile::tempdir()?;
    let valid = root.path().join("valid");
    fs::create_dir(&valid)?;
    let rejected = |reason: &str| -> Result<()> {
        let output = command().arg(root.path()).output()?;
        ensure!(
            output.status.code() == Some(1) && output.stderr == format!("{reason}\n").as_bytes(),
            "expected fixture rejection: {reason}"
        );
        Ok(())
    };
    rejected("fixture count")?;
    let path = valid.join("case.json");
    fs::write(&path, r#"{"records":[]}"#)?;
    rejected("record count")?;
    fs::write(&path, vec![b' '; 1_048_577])?;
    rejected("size")?;
    fs::remove_file(&path)?;
    fs::create_dir(&path)?;
    rejected("file-type")
}

fn inspect(command: impl Fn() -> Command) -> Result<()> {
    let check = |mode: &str, bytes: &[u8], status: i32, code: &str| -> Result<()> {
        let mut input = tempfile::tempfile()?;
        input.write_all(bytes)?;
        input.rewind()?;
        let output = command()
            .args([mode, "--json", "-"])
            .stdin(input)
            .output()?;
        ensure!(
            output.status.code() == Some(status),
            "{mode}: expected exit {status} for {code}"
        );
        let report: Value = serde_json::from_slice(&output.stdout)?;
        ensure!(
            report["valid"] == (status == 0) && report["results"][0]["code"] == code,
            "{mode}: expected {code}"
        );
        Ok(())
    };
    let traces: Value =
        serde_json::from_slice(&fs::read("fixtures/mythic-execution/v0/traces.json")?)?;
    for (mode, invalid, code) in [
        ("request", "malformed", "invalid_request"),
        ("offer", "best-effort", "invalid_offer"),
    ] {
        check(
            mode,
            &serde_json::to_vec(&traces["completed"][mode])?,
            0,
            mode,
        )?;
        check(mode, &serde_json::to_vec(&traces[invalid][mode])?, 1, code)?;
    }
    for (fixture, code) in [
        ("identity-kind-conflict", "identity_kind_conflict"),
        ("revision-conflict", "revision_conflict"),
        ("future-version", "unsupported_version"),
    ] {
        let path = format!("fixtures/mythic-format/v0/invalid/{fixture}.json");
        let case: Value = serde_json::from_slice(&fs::read(path)?)?;
        check("inspect", &serde_json::to_vec(&case["records"])?, 1, code)?;
    }
    check("inspect", b"[{}]", 1, "invalid_record")?;
    check("inspect", b"[", 1, "invalid_json")?;
    check("inspect", br#"[{"x":0,"x":1}]"#, 1, "duplicate_key")?;
    check("inspect", &vec![b' '; 1_048_577], 1, "input_too_large")?;
    let nested = "[".repeat(13) + &"]".repeat(13);
    check("inspect", nested.as_bytes(), 1, "too_deep")?;
    check(
        "inspect",
        &serde_json::to_vec(&[0; 257][..])?,
        1,
        "too_many_items",
    )?;
    check("repair", b"[]", 2, "usage")?;
    let help = command().arg("--help").output()?;
    ensure!(
        help.status.success() && help.stdout.starts_with(b"Usage:"),
        "missing CLI help"
    );
    Ok(())
}
