// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

//! Synthetic principals, an isolated launch and independently mutable probes.
use std::{
    fs::{self, File},
    num::NonZeroU32,
    os::unix::fs::DirBuilderExt,
    path::Path,
};

use mythic_audit::{
    Class, Decision, Entry, History, Id, Observation, ObservedAt, Permission, Reason, Reference,
    Scope,
};
use mythic_recovery::{Access, Host, Launch, Probe, Process, Recorder, Resume, Session, Stores};
use mythic_runtime::{Binding, TaskId};
use mythic_workspace::{Commit, Files, Job, Project};
use tempfile::TempDir;

pub fn id(n: u32) -> Id {
    Id::try_from(format!("urn:uuid:00000000-0000-4000-8000-{n:012x}").as_str()).unwrap()
}

fn reference(n: u32) -> Reference {
    Reference {
        id: id(n),
        revision: n,
    }
}

pub fn launch() -> Launch {
    Launch {
        id: id(1),
        job: Job {
            binding: Binding {
                task: TaskId(id(2)),
                actor: id(3),
                intent: reference(4),
                contract: reference(5),
            },
            operation: reference(6),
        },
    }
}

pub fn process(pid: u32) -> Process {
    Process {
        pid: NonZeroU32::new(pid).unwrap(),
        birth: id(7),
        launch: launch().id,
    }
}

pub fn session() -> Session {
    Session {
        launch: launch().id,
        provider: id(8),
        session: id(9),
    }
}

pub fn claim(n: u32) -> Entry {
    let job = launch().job;
    Entry {
        record: reference(100 + n),
        observed_at: ObservedAt::try_from("2026-12-23T00:00:00Z").unwrap(),
        actor: job.binding.actor,
        intent: job.binding.intent,
        contract: job.binding.contract,
        execution_version: 0,
        policy_version: 0,
        operation: job.operation,
        requested_authority: reference(20),
        required_evidence: reference(21),
        decision: Decision {
            resolved_revision: Some(20),
            scope: Scope::try_from([Permission::ReadGraph].as_slice()).unwrap(),
            class: Class::Simulated,
            reason: Reason::Satisfied,
        },
        observation: Observation::ProviderClaim(mythic_audit::Outcome::Success),
    }
}

pub struct Directories {
    records: File,
    holder: File,
    audit: File,
}

impl Directories {
    pub fn create(root: &Path) -> Self {
        for directory in ["records", "holder", "audit"] {
            fs::DirBuilder::new()
                .mode(0o700)
                .create(root.join(directory))
                .unwrap();
        }
        Self::open(root)
    }

    pub fn open(root: &Path) -> Self {
        Self {
            records: File::open(root.join("records")).unwrap(),
            holder: File::open(root.join("holder")).unwrap(),
            audit: File::open(root.join("audit")).unwrap(),
        }
    }

    pub fn stores(&self) -> Stores<'_> {
        Stores {
            records: &self.records,
            holder: &self.holder,
            audit: &self.audit,
        }
    }

    pub fn start(&self, base: &Commit) -> Recorder<'_> {
        let (history, genesis) = History::create(&self.audit, id(10)).unwrap();
        drop(history);
        wait_for_lock(|| Recorder::create(self.stores(), launch(), base, genesis)).unwrap()
    }
}

pub fn project(dir: &Path) -> Project {
    Project::create(&dir.canonicalize().unwrap().join("managed"), Files::new()).unwrap()
}

pub struct Fixture {
    pub dir: TempDir,
    pub dirs: Directories,
    pub base: Commit,
}

impl Fixture {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let dirs = Directories::create(dir.path());
        let base = project(dir.path()).target().unwrap().clone();
        Self { dir, dirs, base }
    }

    pub fn bound(&self) -> Recorder<'_> {
        self.dirs
            .start(&self.base)
            .bind(process(42), session())
            .unwrap()
    }
}

pub fn access() -> Access {
    Access {
        epoch: 1.try_into().unwrap(),
        resume: Resume::SameSession,
    }
}

type Change = Box<dyn FnOnce(&mut Supervisor) + Send>;

pub struct Supervisor {
    pub permission: Option<Access>,
    pub peer: Probe<()>,
    pub confirmation: Option<(Process, Session)>,
    pub after_probe: Option<Change>,
    pub after_confirm: Option<Change>,
    pub probes: usize,
    pub confirmations: usize,
}

impl Default for Supervisor {
    fn default() -> Self {
        Self {
            permission: Some(access()),
            peer: Probe::Connected(process(42), session(), ()),
            confirmation: Some((process(42), session())),
            after_probe: None,
            after_confirm: None,
            probes: 0,
            confirmations: 0,
        }
    }
}

impl Host for Supervisor {
    type Channel = ();
    fn current(&mut self, _: Launch) -> Option<Access> {
        self.permission
    }
    fn probe(&mut self) -> Probe<()> {
        self.probes += 1;
        if let Some(change) = self.after_probe.take() {
            change(self);
        }
        std::mem::replace(&mut self.peer, Probe::Unknown)
    }
    fn confirm(&mut self, _: &()) -> Option<(Process, Session)> {
        self.confirmations += 1;
        if let Some(change) = self.after_confirm.take() {
            change(self);
        }
        self.confirmation
    }
}

// A parallel test may fork Git while a locked descriptor is open. Linux can
// keep that lock until exec closes the inherited descriptor. Only contend on
// opening a fixture, never retry a write, probe or effect.
pub fn wait_for_lock<T>(
    mut open: impl FnMut() -> Result<T, mythic_recovery::Error>,
) -> Result<T, mythic_recovery::Error> {
    use mythic_recovery::Error;
    use std::time::{Duration, Instant};
    let start = Instant::now();
    loop {
        match open() {
            Err(Error::Busy | Error::Audit(mythic_audit::AuditError::Busy))
                if start.elapsed() < Duration::from_secs(2) =>
            {
                std::thread::sleep(Duration::from_millis(5))
            }
            result => return result,
        }
    }
}

pub fn reopen_when_free<'a, H: Host>(
    stores: Stores<'a>,
    launch: Launch,
    target: Option<&mythic_recovery::Target<'_>>,
    host: &mut H,
) -> Result<mythic_recovery::Recovery<'a, H::Channel>, mythic_recovery::Error> {
    wait_for_lock(|| mythic_recovery::recover(stores, launch, target, host))
}
