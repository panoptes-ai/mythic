// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Local task workspaces for a single trusted, serialized host. See README
//! for exclusive access, authority and recovery obligations. All calls block.
mod files;
mod git;

pub use files::{Blob, Files};
use files::{Image, Root, metadata, stage};
pub use git::Commit;
use git::{Repository, TARGET};
use mythic_audit::Reference;
use mythic_merge::{Approval, Plan};
use mythic_runtime::Binding;
use mythic_store::Store;
use serde_json::{Value, json};
use std::{
    fmt,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Denied,
    Conflict,
    Stale,
    Unsafe,
    Limit,
    Git,
    Io(std::io::ErrorKind),
    Metadata(mythic_store::Error),
    /// Stop mutation and inspect the managed refs before recovery.
    Uncertain,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "workspace {self:?}")
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.kind())
    }
}
impl From<rustix::io::Errno> for Error {
    fn from(e: rustix::io::Errno) -> Self {
        std::io::Error::from(e).into()
    }
}
impl From<mythic_store::Error> for Error {
    fn from(e: mythic_store::Error) -> Self {
        Self::Metadata(e)
    }
}
type Result<T> = std::result::Result<T, Error>;

/// Supplied by the authenticated host from the same RUN-01 exchange.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Job {
    pub binding: Binding,
    pub operation: Reference,
}

/// Each approval covers this invocation only. Deny stale ownership, unknown
/// authority, active writers or files that cannot be retained in history.
pub enum Effect<'a> {
    Allocate {
        base: &'a Commit,
        files: &'a Files,
    },
    Inspect {
        path: &'a Path,
    },
    Retain {
        base: &'a Commit,
        files: &'a Files,
    },
    Reconcile {
        inputs: &'a Inputs,
        additions: &'a [Value],
    },
    Publish {
        /// None before private staging, then the exact commit to publish.
        result: Option<&'a Commit>,
        inputs: &'a Inputs,
        files: &'a Files,
    },
    Remove {
        path: &'a Path,
        retained: &'a Commit,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inputs {
    pub base: Commit,
    pub candidate: Commit,
    pub target: Commit,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub job: Job,
    pub inputs: Inputs,
    pub result: Commit,
}

struct Revision {
    commit: Commit,
    files: Files,
}

struct Workspace {
    path: PathBuf,
    root: Root,
    expected: Image,
}

impl Workspace {
    fn read(&self) -> Result<Image> {
        self.root.check(&self.path)?;
        let image = self.root.capture()?;
        self.root.check(&self.path)?;
        Ok(image)
    }

    fn unchanged(&self) -> Result<()> {
        if self.read()? != self.expected {
            return Err(Error::Stale);
        }
        Ok(())
    }
}

struct Task {
    job: Job,
    base: Arc<Revision>,
    branch: String,
    workspace: Option<Workspace>,
    candidate: Option<Commit>,
    receipt: Option<Receipt>,
}

impl Task {
    fn workspace(&self) -> Result<&Workspace> {
        self.workspace.as_ref().ok_or(Error::Stale)
    }
    fn inputs(&self, target: &Commit) -> Result<Inputs> {
        Ok(Inputs {
            base: self.base.commit.clone(),
            candidate: self.candidate.clone().ok_or(Error::Stale)?,
            target: target.clone(),
        })
    }
    fn message(&self, inputs: Option<&Inputs>) -> String {
        let b = self.job.binding;
        json!({
            "task": b.task.0,
            "actor": b.actor,
            "operation": self.job.operation,
            "intent": b.intent,
            "contract": b.contract,
            "base": self.base.commit.id(),
            "candidate": inputs.map(|i|i.candidate.id()),
            "target": inputs.map(|i|i.target.id()),
        })
        .to_string()
    }
}

/// One private Git target. No user index, checkout or repo configuration is opened.
/// A single owner serializes transitions. Different task directories can be
/// edited concurrently between transitions.
pub struct Project {
    root: Root,
    path: PathBuf,
    repo: Repository,
    target: Arc<Revision>,
    tasks: Vec<Task>,
    uncertain: bool,
}

impl Project {
    /// Bootstrap a new managed history from an approved, clean export. The
    /// caller owns the stable private parent and authorizes this exact import.
    /// An existing destination is never adopted or cleaned up.
    pub fn create(path: &Path, mut files: Files) -> Result<Self> {
        let parent = path.parent().ok_or(Error::Unsafe)?;
        Root::open(parent)?;
        files::validate(&files)?;
        std::fs::DirBuilder::new().mode(0o700).create(path)?;
        let root = Root::open(path)?;
        let dir = stage(path, &files)?;
        if !files.keys().any(|p| metadata(p)) {
            Store::create(dir.path())?;
            files = Root::open(dir.path())?.capture()?.files;
        } else {
            Store::open(dir.path())?.read()?;
        }
        let repo = Repository::create(path)?;
        let commit = repo.commit(dir.path(), &files, &[], "Managed base")?;
        repo.advance(TARGET, None, &commit)?;
        Ok(Self {
            root,
            path: path.into(),
            repo,
            target: Arc::new(Revision { commit, files }),
            tasks: Vec::new(),
            uncertain: false,
        })
    }

    pub fn history(&self) -> &Path {
        &self.repo.path
    }

    /// Locations that still need custody, including after interruption.
    /// A path is a recovery hint only. Never use it as proof of ownership.
    pub fn remaining(&self) -> impl Iterator<Item = (Job, &Path)> {
        self.tasks
            .iter()
            .filter_map(|t| t.workspace.as_ref().map(|w| (t.job, w.path.as_path())))
    }

    /// Last confirmed target. Refuse to report a cached result as current.
    pub fn target(&self) -> Result<&Commit> {
        self.check()?;
        self.repo.check(TARGET, &self.target.commit)?;
        Ok(&self.target.commit)
    }

    fn check(&self) -> Result<()> {
        if self.uncertain {
            return Err(Error::Uncertain);
        }
        self.root.check(&self.path)
    }

    fn find(&self, job: Job) -> Result<usize> {
        self.check()?;
        self.tasks
            .iter()
            .position(|t| t.job == job)
            .ok_or(Error::Stale)
    }

    /// Allocate once per task and operation revision. The directory survives
    /// handle loss and is removed only by an explicit successful cleanup.
    pub fn allocate(
        &mut self,
        job: Job,
        base: &Commit,
        mut allow: impl FnMut(Effect<'_>) -> bool,
    ) -> Result<PathBuf> {
        if self.target()? != base {
            return Err(Error::Stale);
        }
        if self.tasks.len() >= 32 {
            return Err(Error::Limit);
        }
        if [job.operation, job.binding.intent, job.binding.contract]
            .iter()
            .any(|r| r.revision == 0)
            || self
                .tasks
                .iter()
                .any(|t| t.job.binding.task == job.binding.task || t.job.operation == job.operation)
        {
            return Err(Error::Conflict);
        }
        let mut approved = || {
            allow(Effect::Allocate {
                base,
                files: &self.target.files,
            })
        };
        if !approved() {
            return Err(Error::Denied);
        }
        let dir = stage(&self.path, &self.target.files)?;
        let root = Root::open(dir.path())?;
        let mut expected = root.capture()?;
        if expected.files != self.target.files {
            return Err(Error::Stale);
        }
        // Keep independent file identities, share the verified immutable bytes.
        expected.files.clone_from(&self.target.files);
        if !approved() {
            return Err(Error::Denied);
        }
        if self.target()? != base {
            return Err(Error::Stale);
        }
        let path = dir.keep();
        self.tasks.push(Task {
            job,
            base: Arc::clone(&self.target),
            branch: format!("refs/heads/task-{}", self.tasks.len() + 1),
            workspace: Some(Workspace {
                path: path.clone(),
                root,
                expected,
            }),
            candidate: None,
            receipt: None,
        });
        Ok(path)
    }

    /// Freeze an explicitly reviewed file set. The task never supplies a Git
    /// ref, commit identity, command, or ownership marker.
    pub fn retain(
        &mut self,
        job: Job,
        mut allow: impl FnMut(Effect<'_>) -> bool,
    ) -> Result<Commit> {
        let index = self.find(job)?;
        let task = &self.tasks[index];
        let workspace = task.workspace()?;
        if !allow(Effect::Inspect {
            path: &workspace.path,
        }) {
            return Err(Error::Denied);
        }
        if let Some(candidate) = &task.candidate {
            workspace.unchanged()?;
            self.repo.check(&task.branch, candidate)?;
            return Ok(candidate.clone());
        }
        let image = workspace.read()?;
        let base = &task.base.commit;
        let mut approved = || {
            allow(Effect::Retain {
                base,
                files: &image.files,
            })
        };
        if !approved() {
            return Err(Error::Denied);
        }
        let copy = stage(&self.path, &image.files)?;
        Store::open(copy.path())?.read()?;
        let candidate =
            self.repo
                .commit(copy.path(), &image.files, &[base], &task.message(None))?;
        if !approved() {
            return Err(Error::Denied);
        }
        if workspace.read()? != image {
            return Err(Error::Stale);
        }
        self.repo
            .advance(&task.branch, None, &candidate)
            .inspect_err(|_| self.uncertain = true)?;
        let task = &mut self.tasks[index];
        task.workspace.as_mut().ok_or(Error::Stale)?.expected = image;
        task.candidate = Some(candidate.clone());
        Ok(candidate)
    }

    /// Inspect this task's reviewed input identities before integration.
    pub fn inputs(&self, job: Job) -> Result<Inputs> {
        let task = &self.tasks[self.find(job)?];
        task.inputs(self.target()?)
    }

    /// Publish a conflict-free result as a two-parent commit. Retrying the
    /// same inputs returns the historical receipt without advancing any ref.
    pub fn integrate(
        &mut self,
        job: Job,
        inputs: &Inputs,
        mut allow: impl FnMut(Effect<'_>) -> bool,
    ) -> Result<Receipt> {
        let index = self.find(job)?;
        let task = &self.tasks[index];
        if let Some(receipt) = &task.receipt {
            return if &receipt.inputs == inputs {
                Ok(receipt.clone())
            } else {
                Err(Error::Stale)
            };
        }
        let workspace = task.workspace()?;
        if !allow(Effect::Inspect {
            path: &workspace.path,
        }) {
            return Err(Error::Denied);
        }
        let check = || -> Result<()> {
            if task.inputs(self.target()?)? != *inputs {
                return Err(Error::Stale);
            }
            self.repo.check(&task.branch, &inputs.candidate)?;
            workspace.unchanged()
        };
        check()?;
        let files = merge(
            &self.path,
            [
                &task.base.files,
                &workspace.expected.files,
                &self.target.files,
            ],
            |batch| {
                allow(Effect::Reconcile {
                    inputs,
                    additions: batch,
                })
            },
        )?;
        if !allow(Effect::Publish {
            result: None,
            inputs,
            files: &files,
        }) {
            return Err(Error::Denied);
        }
        let dir = stage(&self.path, &files)?;
        let result = self.repo.commit(
            dir.path(),
            &files,
            &[&inputs.target, &inputs.candidate],
            &task.message(Some(inputs)),
        )?;
        self.repo.verify_retention()?;
        if !allow(Effect::Publish {
            result: Some(&result),
            inputs,
            files: &files,
        }) {
            return Err(Error::Denied);
        }
        check()?;
        self.repo
            .advance(TARGET, Some(&inputs.target), &result)
            .inspect_err(|_| self.uncertain = true)?;
        let receipt = Receipt {
            job,
            inputs: inputs.clone(),
            result: result.clone(),
        };
        self.tasks[index].receipt = Some(receipt.clone());
        self.target = Arc::new(Revision {
            commit: result,
            files,
        });
        Ok(receipt)
    }

    /// Hold exclusive access and independently confirm quiescence and
    /// retention through removal. Refuse changed, replaced or unknown data.
    pub fn cleanup(&mut self, job: Job, mut allow: impl FnMut(Effect<'_>) -> bool) -> Result<()> {
        let index = self.find(job)?;
        let task = &self.tasks[index];
        let Some(workspace) = &task.workspace else {
            return Ok(());
        };
        let retained = task.candidate.as_ref().unwrap_or(&task.base.commit);
        let mut approved = || {
            allow(Effect::Remove {
                path: &workspace.path,
                retained,
            })
        };
        if !approved() {
            return Err(Error::Denied);
        }
        workspace.unchanged()?;
        self.repo.verify_retention()?;
        if !approved() {
            return Err(Error::Denied);
        }
        if task.candidate.is_some() {
            self.repo.check(&task.branch, retained)?;
        } else {
            self.target()?;
        }
        workspace.unchanged()?;
        workspace
            .expected
            .remove(&workspace.root, &workspace.path)?;
        self.tasks[index].workspace = None;
        Ok(())
    }
}

fn merge(
    parent: &Path,
    [base, candidate, target]: [&Files; 3],
    mut allow: impl FnMut(&[Value]) -> bool,
) -> Result<Files> {
    let mut seen = std::collections::BTreeSet::new();
    let mut result = Files::new();
    for name in base
        .keys()
        .chain(candidate.keys())
        .chain(target.keys())
        .filter(|p| !metadata(p) && seen.insert(*p))
    {
        let (old, left, right) = (base.get(name), candidate.get(name), target.get(name));
        let chosen = if old == left {
            right
        } else if old == right || left == right {
            left
        } else {
            return Err(Error::Conflict);
        };
        if let Some(blob) = chosen {
            result.insert(name.clone(), blob.clone());
        }
    }
    let checkout = |files: &Files| {
        stage(
            parent,
            &files
                .iter()
                .filter(|(p, _)| metadata(p))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        )
    };
    let dirs = [
        checkout(base)?,
        checkout(candidate)?,
        checkout(target)?,
        checkout(base)?,
    ];
    let [base, left, right, dest] = dirs.each_ref().map(|d| Store::open(d.path()));
    let (base, left, right, dest) = (base?, left?, right?, dest?);
    let snapshots = [base.read()?, left.read()?, right.read()?];
    let [b, l, r] = &snapshots;
    Plan::new(b, l, r)?
        .clean()?
        .publish([&base, &left, &right], &dest, |values| {
            if allow(values) {
                Approval::Allow
            } else {
                Approval::Deny
            }
        })?;
    result.extend(Root::open(dirs[3].path())?.capture()?.files);
    files::validate(&result)?;
    Ok(result)
}
