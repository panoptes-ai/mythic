// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use uuid::Uuid;

#[derive(Clone)]
pub struct Repo {
    pub root: PathBuf,
    pub remote: String,
}
pub fn execute(cwd: &Path, program: &str, args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Cannot start {program}"))?;
    // Write concurrently so large input and captured output cannot deadlock.
    let writer = input.map(|data| {
        let mut stdin = child.stdin.take().expect("piped stdin");
        let data = data.to_vec();
        std::thread::spawn(move || stdin.write_all(&data))
    });
    let output = child.wait_with_output()?;
    if let Some(writer) = writer {
        writer
            .join()
            .map_err(|_| anyhow::anyhow!("stdin writer panicked"))??;
    }
    ensure!(
        output.status.success(),
        "{program} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output.stdout)
}
impl Repo {
    pub fn discover() -> Result<Self> {
        let root = execute(
            &std::env::current_dir()?,
            "git",
            &["rev-parse", "--show-toplevel"],
            None,
        )?;
        Ok(Self {
            root: PathBuf::from(String::from_utf8(root)?.trim()),
            remote: "origin".into(),
        })
    }
    pub fn run(&self, program: &str, args: &[&str]) -> Result<String> {
        Ok(
            String::from_utf8(execute(&self.root, program, args, None)?)?
                .trim()
                .to_owned(),
        )
    }
    pub fn git(&self, args: &[&str]) -> Result<String> {
        self.run("git", args)
    }
    fn input(&self, args: &[&str], input: &[u8]) -> Result<String> {
        Ok(
            String::from_utf8(execute(&self.root, "git", args, Some(input))?)?
                .trim()
                .into(),
        )
    }
    pub fn identity(&self) -> Result<String> {
        let directory = PathBuf::from(self.git(&["rev-parse", "--absolute-git-dir"])?);
        let path = directory.join("mythic-factory-id");
        if !path.exists() {
            let mut temp = tempfile::NamedTempFile::new_in(&directory)?;
            write!(temp, "{}", Uuid::new_v4())?;
            temp.flush()?;
            match fs::hard_link(temp.path(), &path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.into()),
            }
        }
        let value = fs::read_to_string(path)?.trim().to_owned();
        Uuid::parse_str(&value).context("Invalid workspace identity")?;
        Ok(value)
    }
    pub fn target(&self) -> Result<String> {
        let refs = self.git(&["ls-remote", &self.remote, "refs/heads/main"])?;
        let sha = refs
            .split_whitespace()
            .next()
            .context("Missing remote main")?;
        self.git(&[
            "fetch",
            "--quiet",
            "--no-write-fetch-head",
            &self.remote,
            sha,
        ])?;
        Ok(sha.into())
    }
    pub fn policy(&self, revision: &str) -> Result<(Policy, Features)> {
        let raw = self.git(&["show",&format!("{revision}:{POLICY_PATH}")])
            .with_context(|| format!("Factory policy unavailable at accepted revision {revision}; merge the reviewed bootstrap to main before activation"))?;
        parse_policy(
            &raw,
            &self.git(&["show", &format!("{revision}:{ROADMAP_PATH}")])?,
        )
    }
    pub fn paths(&self, target: &str, head: &str) -> Result<Vec<String>> {
        let output = execute(
            &self.root,
            "git",
            &["diff", "--no-renames", "--name-only", "-z", target, head],
            None,
        )?;
        // Preserve leading/trailing whitespace; reject unsupported non-UTF8 paths rather than misclassify.
        let output =
            String::from_utf8(output).context("Non-UTF8 paths require explicit handling")?;
        let paths: Vec<_> = output
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect();
        ensure!(!paths.is_empty(), "Empty candidate");
        Ok(paths)
    }
    pub fn candidate(&self, claim: &Claim, target: &str) -> Result<String> {
        ensure!(
            self.git(&["branch", "--show-current"])? == claim.branch,
            "Wrong claimed branch"
        );
        ensure!(
            self.git(&["status", "--porcelain"])?.is_empty(),
            "Commit/preserve all changes before integration"
        );
        let head = self.git(&["rev-parse", "HEAD"])?;
        self.git(&["merge-base", "--is-ancestor", target, &head])?;
        for path in self.paths(target, &head)? {
            ensure!(
                permits(&path, &claim.scope.paths),
                "Unreserved changed path: {path}"
            );
        }
        Ok(head)
    }
    pub fn verify_commands(&self, commands: &[Vec<String>]) -> Result<Vec<Check>> {
        let mut checks = Vec::new();
        for command in commands {
            let (program, args) = command
                .split_first()
                .context("Empty verification command")?;
            eprintln!("Verifying: {}", command.join(" "));
            let output = self.run(
                program,
                &args.iter().map(String::as_str).collect::<Vec<_>>(),
            )?;
            checks.push(Check {
                command: command.clone(),
                result: "pass".into(),
                output_digest: digest(&output)?,
            });
        }
        Ok(checks)
    }
    pub fn verify_roadmap(&self, head: &str, target: &str) -> Result<()> {
        let candidate = tempfile::tempdir()?;
        let trusted = tempfile::tempdir()?;
        let archive = execute(&self.root, "git", &["archive", head], None)?;
        execute(candidate.path(), "tar", &["-x"], Some(&archive))?;
        let archive = execute(
            &self.root,
            "git",
            &["archive", target, "tools/factory"],
            None,
        )?;
        execute(trusted.path(), "tar", &["-x"], Some(&archive))?;
        // Build the accepted validator, never the candidate's proposed code.
        execute(
            trusted.path(),
            "cargo",
            &[
                "build",
                "--manifest-path",
                "tools/factory/Cargo.toml",
                "--locked",
                "--target-dir",
                "build",
                "--bin",
                "mythic-factory",
            ],
            None,
        )?;
        let validator = trusted.path().join("build/debug/mythic-factory");
        execute(
            trusted.path(),
            validator.to_str().context("Invalid validator path")?,
            &[
                "validate-roadmap",
                "--root",
                candidate
                    .path()
                    .to_str()
                    .context("Invalid candidate path")?,
            ],
            None,
        )?;
        Ok(())
    }
}
impl Store for Repo {
    fn read(&self) -> Result<(Option<String>, State)> {
        let refs = self.git(&["ls-remote", &self.remote, LEDGER])?;
        let Some(sha) = refs.split_whitespace().next() else {
            return Ok((None, State::default()));
        };
        self.git(&[
            "fetch",
            "--quiet",
            "--no-write-fetch-head",
            &self.remote,
            sha,
        ])?;
        let load = |revision: &str| -> Result<State> {
            let state: State =
                serde_json::from_str(&self.git(&["show", &format!("{revision}:state.json")])?)?;
            state.validate()?;
            Ok(state)
        };
        let mut state = load(sha)?;
        state.restore_completions(|depth| load(&format!("{sha}~{depth}")))?;
        Ok((Some(sha.into()), state))
    }
    fn cas(&self, parent: Option<&str>, state: &State) -> Result<bool> {
        state.validate()?;
        let blob = self.input(
            &["hash-object", "-w", "--stdin"],
            &serde_json::to_vec(state)?,
        )?;
        let tree = self.input(
            &["mktree"],
            format!("100644 blob {blob}\tstate.json\n").as_bytes(),
        )?;
        let mut args = vec!["commit-tree", &tree];
        if let Some(parent) = parent {
            args.extend(["-p", parent]);
        }
        let commit = self.input(&args, b"Factory transition\n")?;
        if self
            .git(&[
                "-c",
                "core.hooksPath=/dev/null",
                "push",
                "--porcelain",
                &self.remote,
                &format!("{commit}:{LEDGER}"),
            ])
            .is_ok()
        {
            return Ok(true);
        }
        if self.read()?.0.as_deref() != parent {
            return Ok(false);
        }
        bail!("Ledger write failed; inspect Git access and branch rules")
    }
}
