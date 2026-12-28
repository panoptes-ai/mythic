// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

//! Shared pre-push and pull request checks. Run from the repository root.
mod cli;

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    env,
    io::{BufRead, BufReader, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn run(cmd: &mut Command) -> Result<()> {
    eprintln!("+ {cmd:?}");
    let status = cmd
        .stdin(Stdio::null())
        .status()
        .context("starting check")?;
    ensure!(status.success(), "{cmd:?} failed ({status})");
    Ok(())
}

fn cargo(action: &str, manifest: &str) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.args([action, "--manifest-path", manifest]);
    if action != "fmt" {
        cmd.args(["--workspace", "--all-features", "--locked"]);
    }
    cmd
}

fn check(manifest: &str) -> Result<()> {
    run(cargo("fmt", manifest).args(["--all", "--check"]))?;
    run(cargo("check", manifest).arg("--all-targets"))?;
    run(cargo("clippy", manifest).args([
        "--all-targets",
        "--",
        "-D",
        "warnings",
        "-D",
        "clippy::redundant_clone",
        "-D",
        "clippy::needless_collect",
    ]))?;
    run(&mut cargo("build", manifest))?;
    // --all-targets on its own skips rustdoc examples.
    run(cargo("test", manifest).arg("--all-targets"))?;
    if matches!(manifest, "Cargo.toml" | "tools/factory/Cargo.toml") {
        run(cargo("test", manifest).arg("--doc"))?;
    }
    Ok(())
}

fn llvm_tools() -> Result<PathBuf> {
    let output = Command::new("rustc")
        .args(["--print", "target-libdir"])
        .output()?;
    ensure!(output.status.success(), "could not locate Rust tools");
    let rust = Path::new(std::str::from_utf8(&output.stdout)?.trim()).join("../bin");
    let mut dirs = vec![rust];
    if let Some(prefix) = env::var_os("HOMEBREW_PREFIX") {
        dirs.push(PathBuf::from(prefix).join("opt/llvm/bin"));
    }
    dirs.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
    dirs.into_iter()
        .find(|dir| dir.join("llvm-cov").is_file() && dir.join("llvm-profdata").is_file())
        .context("install rustup component llvm-tools-preview or put matching LLVM tools on PATH")
}

fn coverage(llvm: &Path, tool: &str) -> Result<()> {
    let manifest = format!("tools/{tool}/Cargo.toml");
    let tmp = tempfile::tempdir()?;
    let profile = tmp.path().join("coverage.profdata");
    let instrument = |action| {
        let mut cmd = cargo(action, &manifest);
        cmd.env("CARGO_TARGET_DIR", "tools/factory/target/coverage")
            .env("RUSTFLAGS", "-C instrument-coverage")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .env("LLVM_PROFILE_FILE", tmp.path().join("%p-%m.profraw"));
        cmd
    };

    // Inspector tests clear the child's environment and assert zero file writes.
    // Run the instrumented CLI cases separately with a private profile directory.
    let tests = tool != "mythic-inspect";
    let mut build = instrument("build");
    if tests {
        build.arg("--all-targets");
    }
    let mut artifacts = tempfile::tempfile()?;
    run(build
        .arg("--message-format=json-render-diagnostics")
        .stdout(artifacts.try_clone()?))?;
    let mut report = Command::new(llvm.join("llvm-cov"));
    report
        .args(["export", "--summary-only", "--instr-profile"])
        .arg(&profile);
    let mut executable = None;
    artifacts.rewind()?;
    for line in BufReader::new(artifacts).lines() {
        let message: Value = serde_json::from_str(&line?)?;
        if let Some(path) = message["executable"].as_str() {
            report.arg("--object").arg(path);
            if message["target"]["kind"][0] == "bin" && message["profile"]["test"] == false {
                ensure!(executable.is_none(), "ambiguous CLI for {tool}");
                executable = Some(PathBuf::from(path));
            }
        }
    }
    if tests {
        run(instrument("test").arg("--all-targets"))?;
    }
    let executable = executable.context("missing CLI in Cargo artifacts")?;
    cli::verify(tool, &executable, &tmp.path().join("%p-%m.profraw"))?;
    run(Command::new(llvm.join("llvm-profdata"))
        .args(["merge", "--sparse", "-o"])
        .arg(&profile)
        .arg(tmp.path()))?;
    let result = report
        .arg("--sources")
        .arg(format!("tools/{tool}/src"))
        .stderr(Stdio::inherit())
        .output()?;
    ensure!(result.status.success(), "llvm-cov failed for {tool}");
    let summary: Value = serde_json::from_slice(&result.stdout)?;
    require_coverage(tool, &summary["data"][0]["totals"]["lines"])
}

fn require_coverage(tool: &str, lines: &Value) -> Result<()> {
    let minimum: u64 = if tool == "execution-fixtures" { 92 } else { 90 };
    let total = lines["count"].as_u64().context("missing line count")?;
    let covered = lines["covered"].as_u64().context("missing covered lines")?;
    ensure!(total > 0 && covered <= total, "invalid coverage for {tool}");
    let percent = 100.0 * covered as f64 / total as f64;
    println!("{tool}: {percent:.2}% line coverage ({covered}/{total}), minimum {minimum}%");
    ensure!(
        u128::from(covered) * 100 >= u128::from(minimum) * u128::from(total),
        "{tool} coverage below {minimum}%"
    );
    Ok(())
}

fn main() -> Result<()> {
    let llvm = llvm_tools()?;
    check("Cargo.toml")?;
    // These independently claimed libraries land in separate changes.
    for manifest in [
        "crates/mythic-enforcement/Cargo.toml",
        "crates/mythic-audit/Cargo.toml",
        "crates/mythic-credentials/Cargo.toml",
        "crates/mythic-runtime/Cargo.toml",
        "crates/mythic-workspace/Cargo.toml",
        "crates/mythic-cancellation/Cargo.toml",
        "crates/mythic-revocation/Cargo.toml",
        "crates/mythic-recovery/Cargo.toml",
        "crates/mythic-inventory/Cargo.toml",
        "crates/mythic-relationships/Cargo.toml",
        "crates/mythic-analysis/Cargo.toml",
        "crates/mythic-decisions/Cargo.toml",
        "crates/mythic-context/Cargo.toml",
        "crates/mythic-scheduler/Cargo.toml",
        "crates/mythic-events/Cargo.toml",
        "crates/mythic-store/Cargo.toml",
        "crates/mythic-watch/Cargo.toml",
        "crates/mythic-merge/Cargo.toml",
    ] {
        if Path::new(manifest).try_exists()? {
            check(manifest)?;
            run(cargo("test", manifest).arg("--doc"))?;
        }
    }
    let mut tools = vec![
        "factory",
        "execution-fixtures",
        "format-fixtures",
        "mythic-inspect",
    ];
    if Path::new("tools/mythic-migrate/Cargo.toml").try_exists()? {
        tools.push("mythic-migrate");
    }
    for tool in &tools {
        check(&format!("tools/{tool}/Cargo.toml"))?;
    }
    for tool in tools {
        coverage(&llvm, tool)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn exact_coverage_floor_passes() -> Result<()> {
        require_coverage("sample", &json!({"count": 10, "covered": 9}))
    }

    #[test]
    fn execution_fixtures_keep_the_stricter_floor() {
        assert!(
            require_coverage("execution-fixtures", &json!({"count": 100, "covered": 91})).is_err()
        );
    }

    #[test]
    fn rounding_cannot_hide_a_coverage_regression() {
        assert!(require_coverage("sample", &json!({"count": 100000, "covered": 89999})).is_err());
    }

    #[test]
    fn empty_or_inconsistent_reports_fail() {
        for report in [
            json!({}),
            json!({"count": 0, "covered": 0}),
            json!({"count": 1, "covered": 2}),
        ] {
            assert!(require_coverage("sample", &report).is_err());
        }
    }
}
