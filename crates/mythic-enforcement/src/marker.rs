// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use std::fs::{self, File, Metadata, Permissions};
use std::io::{self, Read};
use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::os::unix::fs::{FileExt, MetadataExt, PermissionsExt};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use tempfile::TempDir;

use super::{Decision, Denial, Exchange, Mechanism, Outcome, Policy, Scope, check};

const HELPER: &str = "mythic-marker";
const MAX_IMAGE: u64 = 64 * 1024 * 1024;
const DEADLINE: Duration = Duration::from_secs(5);

#[cfg(target_os = "macos")]
const MECHANISM: Mechanism = Mechanism::SeatbeltMarker;
#[cfg(target_os = "linux")]
const MECHANISM: Mechanism = Mechanism::SeccompMarker;

struct PrivateDir {
    dir: TempDir,
    handle: File,
}

impl PrivateDir {
    fn create() -> io::Result<Self> {
        // Never resolve TMPDIR, the checkout or a caller-supplied directory.
        let root = if cfg!(target_os = "macos") {
            "/private/tmp"
        } else {
            "/tmp"
        };
        let dir = tempfile::Builder::new()
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in(root)?;
        let handle = File::open(dir.path())?;
        Ok(Self { dir, handle })
    }

    fn bound(&self) -> io::Result<bool> {
        let name = fs::symlink_metadata(self.dir.path())?;
        Ok(name.is_dir()
            && name.mode() & 0o777 == 0o700
            && same_file(&self.handle.metadata()?, &name))
    }

    fn path(&self) -> &std::path::Path {
        self.dir.path()
    }
}

fn install(source: File) -> io::Result<(PrivateDir, File)> {
    let metadata = source.metadata()?;
    if !metadata.is_file() || metadata.len() > MAX_IMAGE {
        return Err(io::ErrorKind::InvalidData.into());
    }

    let install = PrivateDir::create()?;
    let path = install.path().join(HELPER);
    let mut image = File::create_new(&path)?;
    if io::copy(&mut source.take(MAX_IMAGE + 1), &mut image)? > MAX_IMAGE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    drop(image);
    fs::set_permissions(&path, Permissions::from_mode(0o500))?;
    fs::write(install.path().join("canary"), b"untouched")?;
    Ok((install, File::open(path)?))
}

/// Independently provisioned, private test installation. Never derive its
/// trusted digest from project data, an adapter or the runtime candidate.
pub struct VerifiedHelper {
    install: PrivateDir,
    image: File,
    pin: [u8; 32],
    listener: TcpListener,
    port: u16,
}

impl VerifiedHelper {
    /// Explicit host self-test. Runs only the pinned bootstrap, with a real
    /// loopback listener and synthetic canary. No operation is submitted.
    pub fn verify(image: File, pin: [u8; 32], listener: TcpListener) -> Result<Self, Outcome> {
        let unsupported = Outcome::InsufficientEnforcement;
        let addr = listener.local_addr().map_err(|_| unsupported)?;
        if addr.ip() != IpAddr::V4(Ipv4Addr::LOCALHOST) {
            return Err(unsupported);
        }
        let (install, image) = install(image).map_err(|_| unsupported)?;
        let helper = Self {
            install,
            image,
            pin,
            listener,
            port: addr.port(),
        };
        if !matches!(helper.bound(), Ok(true)) {
            return Err(unsupported);
        }
        helper.run()?;
        Ok(helper)
    }

    pub fn listener(&self) -> &TcpListener {
        &self.listener
    }

    pub fn canary(&self) -> PathBuf {
        self.install.path().join("canary")
    }

    // The private installation has exactly one trusted writer. Recheck the
    // pinned object and its binding before both self-test and real dispatch.
    fn bound(&self) -> io::Result<bool> {
        let metadata = self.image.metadata()?;
        if !self.install.bound()?
            || metadata.nlink() != 1
            || metadata.len() > MAX_IMAGE
            || metadata.mode() & 0o7777 != 0o500
        {
            return Ok(false);
        }
        let mut digest = Sha256::new();
        let mut buffer = [0; 8192];
        let mut offset = 0;
        while offset < metadata.len() {
            let count = self.image.read_at(&mut buffer, offset)?;
            if count == 0 {
                return Ok(false);
            }
            digest.update(&buffer[..count]);
            offset += count as u64;
        }
        let name = fs::symlink_metadata(self.install.path().join(HELPER))?;
        Ok(name.is_file() && same_file(&metadata, &name) && digest.finalize()[..] == self.pin)
    }

    fn run(&self) -> Result<(), Outcome> {
        let dir = self.install.path();
        let child = Command::new(dir.join(HELPER))
            .arg(self.port.to_string())
            .current_dir(dir)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Outcome::InsufficientEnforcement)?;
        supervise(child, DEADLINE)
    }
}

fn supervise(mut child: Child, timeout: Duration) -> Result<(), Outcome> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(_)) => return Err(Outcome::InsufficientEnforcement),
            Ok(None) => std::thread::sleep(Duration::from_millis(2)),
            Err(_) => break,
        }
    }
    // The pinned bootstrap never creates a descendant before confinement.
    // After confinement process creation is denied. Always reap even on error.
    let killed = child.kill();
    let reaped = child.wait();
    if killed.is_err() || reaped.is_err() {
        return Err(Outcome::Unknown);
    }
    Err(Outcome::InsufficientEnforcement)
}

#[derive(PartialEq)]
enum Stage {
    Queued,
    Reaped,
    Spent,
}

/// A one-shot, host-owned synthetic operation. The broker alone owns the
/// private directory and keeps the original descriptor until disposal.
pub struct MarkerTest<'a> {
    exchange: Exchange<'a>,
    approved: Policy,
    helper: Option<&'a VerifiedHelper>,
    directory: PrivateDir,
    graph: File,
    stage: Stage,
}

fn same_file(a: &Metadata, b: &Metadata) -> bool {
    a.dev() == b.dev() && a.ino() == b.ino()
}

impl<'a> MarkerTest<'a> {
    /// Prepare an empty disposable resource. No command runs at queue time.
    pub fn queue(
        exchange: Exchange<'a>,
        approved: Policy,
        helper: Option<&'a VerifiedHelper>,
    ) -> Result<Self, Outcome> {
        let directory = PrivateDir::create().map_err(|_| Outcome::InsufficientEnforcement)?;
        let graph = File::create_new(directory.path().join("supplied-graph"))
            .map_err(|_| Outcome::InsufficientEnforcement)?;
        Ok(Self {
            exchange,
            approved,
            helper,
            directory,
            graph,
            stage: Stage::Queued,
        })
    }

    /// For independent observation and controlled substitution tests only.
    pub fn target(&self) -> PathBuf {
        self.directory.path().join("supplied-graph")
    }

    fn bound(&self) -> io::Result<bool> {
        if let Some(helper) = self.helper
            && !helper.bound()?
        {
            return Ok(false);
        }
        if !self.directory.bound()? {
            return Ok(false);
        }
        let original = self.graph.metadata()?;
        let name = fs::symlink_metadata(self.target())?;
        Ok(name.is_file()
            && original.nlink() == 1
            && original.len() == 0
            && same_file(&original, &name))
    }

    fn recheck(&self, current: &Policy, expected: Stage) -> Decision {
        let mechanism = if self.helper.is_some() {
            MECHANISM
        } else {
            Mechanism::Native
        };
        let decision = check(self.exchange, current, Scope::MARKER, mechanism, || {
            matches!(self.bound(), Ok(true))
        });
        if self.stage != expected
            || (decision.outcome == Outcome::Allowed && self.approved != *current)
        {
            return decision.blocked(Outcome::Denied(Denial::Stale));
        }
        decision
    }

    pub fn preview(&self) -> Decision {
        self.recheck(&self.approved, Stage::Queued)
    }

    /// Serialize admission with the host policy owner. Run off the UI thread.
    /// Only successful termination enables the independent marker effect.
    pub fn launch(&mut self, current: &Policy) -> Decision {
        let decision = self.recheck(current, Stage::Queued);
        self.stage = Stage::Spent;
        if decision.outcome != Outcome::Allowed {
            return decision;
        }
        let Some(helper) = self.helper else {
            return decision.blocked(Outcome::InsufficientEnforcement);
        };
        if let Err(outcome) = helper.run() {
            return decision.blocked(outcome);
        }
        self.stage = Stage::Reaped;
        decision
    }

    /// Re-resolve current authority after the wait. Never reopen by name.
    pub fn commit(&mut self, current: &Policy) -> Decision {
        let decision = self.recheck(current, Stage::Reaped);
        self.stage = Stage::Spent;
        if decision.outcome != Outcome::Allowed {
            return decision;
        }
        if self.graph.write_at(b"1", 0).is_ok_and(|count| count == 1) {
            decision
        } else {
            decision.blocked(Outcome::Unknown)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::process::{Pid, WaitOptions, waitpid};

    #[test]
    fn deadline_kills_and_reaps_a_non_exiting_child() {
        let child = Command::new("/bin/sleep")
            .arg("30")
            .current_dir("/")
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let pid = Pid::from_child(&child);
        assert_eq!(
            supervise(child, Duration::ZERO),
            Err(Outcome::InsufficientEnforcement)
        );
        assert_eq!(
            waitpid(Some(pid), WaitOptions::NOHANG).unwrap_err(),
            rustix::io::Errno::CHILD
        );
    }
}
