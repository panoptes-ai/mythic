// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Git only sees a fresh host-owned object database and private staging
//! copies. No Git command runs in a task or user checkout.
use crate::{Error, Files, Result, files::Root};
use rustix::process::{Pid, Signal, kill_process_group};
use std::{
    io::{Read, Seek, Write},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(crate) const TARGET: &str = "refs/heads/main";
const EMPTY: &str = "0000000000000000000000000000000000000000";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Commit(String);

impl Commit {
    pub fn id(&self) -> &str {
        &self.0
    }
}

fn object_id(value: &str) -> Result<&str> {
    if value.len() == 40 && value.bytes().all(|c| c.is_ascii_hexdigit()) {
        Ok(value)
    } else {
        Err(Error::Git)
    }
}

pub(crate) struct Repository {
    pub path: PathBuf,
    root: Root,
}

impl Repository {
    pub fn create(root: &Path) -> Result<Self> {
        let path = root.join("history.git");
        std::fs::create_dir(&path)?;
        let repo = Self {
            root: Root::open(&path)?,
            path,
        };
        repo.run(
            &[
                "init",
                "--quiet",
                "--bare",
                "--template=",
                "--initial-branch=main",
                "--object-format=sha1",
            ],
            &[],
        )?;
        Ok(repo)
    }

    // Output is limited by construction to at most one OID per bounded file.
    // Anonymous files avoid a pipe deadlock while waiting for exit.
    fn run(&self, args: &[&str], input: &[u8]) -> Result<String> {
        self.root.check(&self.path)?;
        let mut stdin = tempfile::tempfile_in(&self.path)?;
        stdin.write_all(input)?;
        stdin.rewind()?;
        let mut stdout = tempfile::tempfile_in(&self.path)?;
        let mut child = Command::new("/usr/bin/git")
            .current_dir(&self.path)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("GIT_DIR", &self.path)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_ALLOW_PROTOCOL", "")
            .env("GIT_TERMINAL_PROMPT", "0")
            .args([
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "gc.auto=0",
                "-c",
                "user.name=Workspace",
                "-c",
                "user.email=local@example.invalid",
            ])
            .args(args)
            .process_group(0)
            .stdin(stdin)
            .stdout(stdout.try_clone()?)
            .stderr(Stdio::null())
            .spawn()?;
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(Some(_)) => return Err(Error::Git),
                Ok(None) if start.elapsed() < Duration::from_secs(10) => {
                    thread::sleep(Duration::from_millis(3))
                }
                _ => {
                    let killed = kill_process_group(Pid::from_child(&child), Signal::KILL);
                    child.wait()?;
                    killed?;
                    return Err(Error::Git);
                }
            }
        }
        stdout.rewind()?;
        let mut out = String::new();
        stdout.take(32769).read_to_string(&mut out)?;
        if out.len() > 32768 {
            return Err(Error::Limit);
        }
        Ok(out)
    }

    pub fn check(&self, branch: &str, expected: &Commit) -> Result<()> {
        let oid = self.run(
            &["rev-parse", "--verify", &format!("{branch}^{{commit}}")],
            &[],
        )?;
        if oid.trim_end() != expected.id() {
            return Err(Error::Stale);
        }
        Ok(())
    }

    // A ref alone does not prove the files can be recovered after deletion.
    pub fn verify_retention(&self) -> Result<()> {
        self.run(
            &[
                "fsck",
                "--strict",
                "--no-reflogs",
                "--no-dangling",
                "--no-progress",
            ],
            &[],
        )?;
        Ok(())
    }

    // No ref changes until this single compare-and-swap. An ambiguous exit
    // requires inspection even if Git might have already moved the ref.
    pub fn advance(&self, branch: &str, old: Option<&Commit>, next: &Commit) -> Result<()> {
        self.run(
            &[
                "update-ref",
                "--no-deref",
                branch,
                next.id(),
                old.map_or(EMPTY, Commit::id),
            ],
            &[],
        )
        .map_err(|_| Error::Uncertain)?;
        Ok(())
    }

    pub fn commit(
        &self,
        dir: &Path,
        files: &Files,
        parents: &[&Commit],
        message: &str,
    ) -> Result<Commit> {
        // Hash bytes directly. Ignore attributes, filters and ignore rules.
        let mut paths = Vec::new();
        for name in files.keys() {
            let path = dir.join(name);
            let value = path.to_str().ok_or(Error::Unsafe)?;
            if value.contains(['\n', '\r']) || paths.len() + value.len() > 256 * 1024 {
                return Err(Error::Limit);
            }
            paths.extend_from_slice(value.as_bytes());
            paths.push(b'\n');
        }
        let hashes = self.run(
            &["hash-object", "-w", "--no-filters", "--stdin-paths"],
            &paths,
        )?;
        let mut ids = hashes.lines();
        let mut index = Vec::new();
        for (name, blob) in files {
            let id = object_id(ids.next().ok_or(Error::Git)?)?;
            let mode = if blob.executable { "100755" } else { "100644" };
            write!(index, "{mode} {id}\t{name}\0")?;
        }
        if ids.next().is_some() {
            return Err(Error::Git);
        }
        self.run(&["read-tree", "--empty"], &[])?;
        self.run(&["update-index", "-z", "--index-info"], &index)?;
        let tree = self.run(&["write-tree"], &[])?;
        let mut args = vec!["commit-tree", object_id(tree.trim_end())?];
        for parent in parents {
            args.extend(["-p", parent.id()]);
        }
        let output = self.run(&args, message.as_bytes())?;
        Ok(Commit(object_id(output.trim_end())?.to_owned()))
    }
}
