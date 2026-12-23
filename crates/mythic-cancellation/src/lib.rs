// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Blocking, single-owner cancellation for the trusted RUN-03 fixture only.
//! See README for custody, authorization and independent teardown requirements.

mod native;

use std::{
    fmt,
    fs::File,
    path::{Path, PathBuf},
    process::ExitStatus,
    thread,
    time::{Duration, Instant},
};

use mythic_workspace::{Commit, Effect, Job, Project};
use native::Session;

const GRACE: Duration = Duration::from_millis(250);
const CONFIRM: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(5);

/// Process-local exchange identity. No deserialization or PID-based lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Launch {
    pub job: Job,
    nonce: [u8; 16],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scenario {
    Cooperate,
    ParentFirst,
    Disconnect,
    Stall,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Request {
    Pending,
    Sent,
    Disconnected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reply {
    Pending,
    Acknowledged,
    Disconnected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Escalation {
    None,
    Sent,
    Failed(std::io::ErrorKind),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Removal {
    Pending,
    Interrupted { remaining: bool },
    Removed(Commit),
}

/// Historical observations, never authority. Only `verified` proves quiescence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Evidence {
    pub launch: Launch,
    pub request: Request,
    pub reply: Reply,
    pub escalation: Escalation,
    pub parent_exited: bool,
    pub reaped: Option<ExitStatus>,
    pub verified: bool,
    pub removal: Removal,
}

/// A trusted host returns the currently authorized launch, or None.
/// Keep policy and exclusive ownership stable through each effect.
#[derive(Debug)]
pub enum Action<'a> {
    Request,
    Escalate,
    Remove {
        path: &'a Path,
        retained: &'a Commit,
    },
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    Denied,
    Stale,
    Unsupported,
    Spawn(std::io::ErrorKind),
    NotRequested,
    Unverified,
    LostCustody,
    Cleanup(mythic_workspace::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cancellation {self:?}")
    }
}

impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

/// Owns the only wait handle. Keep this on a blocking worker until verified.
pub struct Tree {
    session: Session,
    workspace: PathBuf,
    requested: Option<Instant>,
    evidence: Evidence,
}

fn workspace(project: &Project, job: Job) -> Option<&Path> {
    project
        .remaining()
        .find_map(|(id, path)| (id == job).then_some(path))
}

impl Tree {
    /// Provision only Cargo's reviewed test binary with its trusted SHA-256.
    /// Admission covers the fixed pair and their independent fixture lifetime.
    /// Recheck the same provisional launch on every pre-exec busy retry.
    pub fn launch(
        project: &Project,
        job: Job,
        image: File,
        pin: [u8; 32],
        scenario: Scenario,
        mut admit: impl FnMut(Launch) -> bool,
    ) -> Result<Self> {
        let workspace = workspace(project, job).ok_or(Error::Stale)?.to_owned();
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).map_err(|_| Error::Unsupported)?;
        let launch = Launch { job, nonce };
        let session = Session::start(image, pin, scenario, || admit(launch))?;
        Ok(Self {
            session,
            workspace,
            requested: None,
            evidence: Evidence {
                launch,
                request: Request::Pending,
                reply: Reply::Pending,
                escalation: Escalation::None,
                parent_exited: false,
                reaped: None,
                verified: false,
                removal: Removal::Pending,
            },
        })
    }

    pub fn evidence(&self) -> &Evidence {
        &self.evidence
    }

    /// For independent liveness probes only. Never pass these to a signal API.
    pub fn fixture_pids(&self) -> (u32, u32) {
        self.session.pids()
    }

    fn check(&self, current: Option<Launch>) -> Result<()> {
        match current {
            None => Err(Error::Denied),
            Some(id) if id == self.evidence.launch => Ok(()),
            Some(_) => Err(Error::Stale),
        }
    }

    /// Deliver at most one request. A replay never starts or resumes escalation.
    pub fn request(
        &mut self,
        target: Launch,
        authorize: impl FnOnce(Action<'_>) -> Option<Launch>,
    ) -> Result<()> {
        self.check(Some(target))?;
        if self.requested.is_some() || self.evidence.verified {
            return Ok(());
        }
        self.check(authorize(Action::Request))?;
        self.session.observe(&mut self.evidence)?;
        if !self.evidence.verified {
            self.evidence.request = if self.evidence.parent_exited {
                Request::Disconnected
            } else {
                self.session.request()
            };
            self.requested = Some(Instant::now());
        }
        Ok(())
    }

    /// Observe or reap without delivering any new effects.
    pub fn observe(&mut self) -> Result<&Evidence> {
        self.session.observe(&mut self.evidence)?;
        Ok(&self.evidence)
    }

    fn wait_until(&mut self, deadline: Instant) -> Result<bool> {
        loop {
            if self.observe()?.verified {
                return Ok(true);
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(false);
            }
            thread::sleep(POLL.min(remaining));
        }
    }

    /// Wait through the original grace period. A denial preserves custody for
    /// passive observation or a separately authorized attempt.
    pub fn finish(&mut self, authorize: impl FnOnce(Action<'_>) -> Option<Launch>) -> Result<()> {
        if self.evidence.verified {
            return Ok(());
        }
        let start = self.requested.ok_or(Error::NotRequested)?;
        if self.wait_until(start + GRACE)? {
            return Ok(());
        }
        if self.evidence.escalation == Escalation::None && self.evidence.reaped.is_none() {
            self.check(authorize(Action::Escalate))?;
            self.session.escalate(&mut self.evidence)?;
        }
        if self.wait_until(Instant::now() + CONFIRM)? {
            Ok(())
        } else {
            Err(Error::Unverified)
        }
    }

    /// Explicit disposition of one stopped launch against a reviewed retained
    /// commit. On interruption inspect `remaining` and recover under RUN-02.
    pub fn remove(
        &mut self,
        project: &mut Project,
        target: Launch,
        disposition: &Commit,
        mut authorize: impl FnMut(Action<'_>) -> Option<Launch>,
    ) -> Result<()> {
        self.check(Some(target))?;
        if !self.evidence.verified {
            return Err(Error::Unverified);
        }
        if let Removal::Removed(commit) = &self.evidence.removal {
            return if commit == disposition && workspace(project, target.job).is_none() {
                Ok(())
            } else {
                Err(Error::Stale)
            };
        }
        if workspace(project, target.job) != Some(&self.workspace) {
            return Err(Error::Stale);
        }
        let result = project.cleanup(target.job, |effect| {
            let Effect::Remove { path, retained } = effect else {
                return false;
            };
            path == self.workspace
                && retained == disposition
                && authorize(Action::Remove { path, retained }) == Some(target)
        });
        if let Err(error) = result {
            self.evidence.removal = Removal::Interrupted {
                remaining: self.remaining(project).is_some(),
            };
            return Err(Error::Cleanup(error));
        }
        self.evidence.removal = Removal::Removed(disposition.clone());
        Ok(())
    }

    /// A recovery hint from the managed owner, never proof of file identity.
    pub fn remaining<'a>(&self, project: &'a Project) -> Option<&'a Path> {
        workspace(project, self.evidence.launch.job).filter(|p| *p == self.workspace)
    }
}
