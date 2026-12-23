// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Private session custody. The host is the sole waiter for the leader.
//! The trusted leaf inherits the session and never changes groups or forks.

use std::{
    fs::{self, File, Permissions},
    io::{self, Read, Write},
    net::Shutdown,
    os::{
        fd::OwnedFd,
        unix::{fs::PermissionsExt, net::UnixStream},
    },
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use rustix::{
    io::{Errno, ioctl_fionbio},
    process::{Pid, Signal, WaitId, WaitIdOptions, getpgid, getsid, kill_process_group, waitid},
};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

use super::{CONFIRM, Error, Escalation, Evidence, POLL, Reply, Request, Result, Scenario};

const HELPER: &str = "mythic-stop-fixture";
const MAX_IMAGE: u64 = 64 * 1024 * 1024;

fn install(image: File, pin: [u8; 32]) -> io::Result<TempDir> {
    let metadata = image.metadata()?;
    if !metadata.is_file() || metadata.len() > MAX_IMAGE {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let root = if cfg!(target_os = "macos") {
        "/private/tmp"
    } else {
        "/tmp"
    };
    let dir = tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir_in(root)?;
    let path = dir.path().join(HELPER);
    let mut file = File::create_new(&path)?;
    let mut input = image.take(MAX_IMAGE + 1);
    let mut hash = Sha256::new();
    let mut buffer = [0; 8192];
    loop {
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        file.write_all(&buffer[..n])?;
    }
    if input.limit() == 0 || hash.finalize()[..] != pin {
        return Err(io::ErrorKind::InvalidData.into());
    }
    fs::set_permissions(path, Permissions::from_mode(0o500))?;
    Ok(dir)
}

// Concurrent forks can briefly inherit a writable descriptor to our
// installation before close-on-exec. Retry only ETXTBSY, which occurs
// before the fixture starts. Never retry an uncertain startup.
fn spawn(
    mut admit: impl FnMut() -> bool,
    mut attempt: impl FnMut() -> io::Result<Child>,
) -> Result<Child> {
    for delay_ms in [0, 5, 10, 20, 40] {
        if delay_ms != 0 {
            thread::sleep(Duration::from_millis(delay_ms));
        }
        if !admit() {
            return Err(Error::Denied);
        }
        match attempt() {
            Err(e) if e.kind() == io::ErrorKind::ExecutableFileBusy => continue,
            result => return result.map_err(|e| Error::Spawn(e.kind())),
        }
    }
    Err(Error::Spawn(io::ErrorKind::ExecutableFileBusy))
}

pub(super) struct Session {
    _install: TempDir,
    parent: Child,
    link: UnixStream,
    leaf: Pid,
    lost: bool,
}

impl Session {
    pub(super) fn start(
        image: File,
        pin: [u8; 32],
        scenario: Scenario,
        admit: impl FnMut() -> bool,
    ) -> Result<Self> {
        if !cfg!(any(target_os = "linux", target_os = "macos")) {
            return Err(Error::Unsupported);
        }
        let install = install(image, pin).map_err(|_| Error::Unsupported)?;
        let (link, peer) = UnixStream::pair().map_err(|_| Error::Unsupported)?;
        let mode = match scenario {
            Scenario::Cooperate => "cooperate",
            Scenario::ParentFirst => "parent-first",
            Scenario::Disconnect => "disconnect",
            Scenario::Stall => "stall",
        };
        let mut command = Command::new(install.path().join(HELPER));
        command
            .arg(mode)
            .current_dir(install.path())
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(OwnedFd::from(peer)));
        let parent = spawn(admit, move || command.spawn())?;
        let mut session = Self {
            _install: install,
            parent,
            link,
            leaf: Pid::INIT,
            lost: false,
        };
        session.ready().map_err(|e| session.wait_error(e))?;
        Ok(session)
    }

    fn ready(&mut self) -> io::Result<()> {
        self.link.set_read_timeout(Some(Duration::from_secs(2)))?;
        let mut bytes = [0; 4];
        self.link.read_exact(&mut bytes)?;
        let pid = i32::from_be_bytes(bytes);
        if pid <= 1 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.leaf = Pid::from_raw(pid).ok_or(io::ErrorKind::InvalidData)?;
        let leader = Pid::from_child(&self.parent);
        if leader.is_init() || self.leaf == leader || self.exited()? {
            return Err(io::ErrorKind::InvalidData.into());
        }
        for pid in [leader, self.leaf] {
            if getsid(Some(pid))? != leader || getpgid(Some(pid))? != leader {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        self.link.set_nonblocking(true)?;
        ioctl_fionbio(
            self.parent
                .stdout
                .as_ref()
                .ok_or(io::ErrorKind::BrokenPipe)?,
            true,
        )?;
        Ok(())
    }

    pub(super) fn pids(&self) -> (u32, u32) {
        (self.parent.id(), self.leaf.as_raw_pid().unsigned_abs())
    }

    // WNOWAIT keeps the leader's PID allocated even on parent-first exit.
    // Never probe custody by reopening a PID supplied by a caller.
    fn exited(&self) -> io::Result<bool> {
        let opts = WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT;
        let status = waitid(WaitId::Pid(Pid::from_child(&self.parent)), opts)?;
        Ok(status.is_some())
    }

    fn wait_error(&mut self, error: io::Error) -> Error {
        if error.raw_os_error() == Some(Errno::CHILD.raw_os_error()) {
            self.lost = true;
            Error::LostCustody
        } else {
            Error::Unverified
        }
    }

    // Both processes retain the same private endpoint through exit. No
    // further bytes are valid after the readiness message.
    fn drained(&mut self) -> Result<bool> {
        match self.link.read(&mut [0]) {
            Ok(0) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
            _ => Err(Error::Unverified),
        }
    }

    pub(super) fn request(&mut self) -> Request {
        match self.parent.stdin.as_mut().map(|pipe| pipe.write(b"C")) {
            Some(Ok(1)) => Request::Sent,
            _ => Request::Disconnected,
        }
    }

    fn reply(&mut self) -> Reply {
        let mut byte = [0];
        match self.parent.stdout.as_mut().map(|pipe| pipe.read(&mut byte)) {
            Some(Ok(1)) if byte == *b"A" => Reply::Acknowledged,
            Some(Err(e)) if e.kind() == io::ErrorKind::WouldBlock => Reply::Pending,
            _ => Reply::Disconnected,
        }
    }

    pub(super) fn observe(&mut self, evidence: &mut Evidence) -> Result<()> {
        if self.lost {
            return Err(Error::LostCustody);
        }
        if evidence.verified {
            return Ok(());
        }
        if evidence.reaped.is_none() {
            let exited = self.exited().map_err(|e| self.wait_error(e))?;
            if evidence.parent_exited && !exited {
                self.lost = true;
                return Err(Error::LostCustody);
            }
            evidence.parent_exited = exited;
            if evidence.reply == Reply::Pending {
                evidence.reply = self.reply();
            }
            // Keep the leader waitable until the leaf endpoint closes.
            if !exited || !self.drained()? {
                return Ok(());
            }
            evidence.reaped = self.parent.try_wait().map_err(|e| self.wait_error(e))?;
        }
        // A closed channel alone is not exit proof. A delayed orphan reaper
        // or reused leaf number can postpone confirmation, never a new kill.
        if evidence.reaped.is_some() {
            match getpgid(Some(self.leaf)) {
                Err(Errno::SRCH) => evidence.verified = true,
                Ok(_) => (),
                Err(_) => return Err(Error::Unverified),
            }
        }
        Ok(())
    }

    pub(super) fn escalate(&mut self, evidence: &mut Evidence) -> Result<()> {
        // Recheck after the host barrier. Reaping permanently disarms us.
        self.observe(evidence)?;
        if evidence.reaped.is_none() && !self.drained()? {
            let group = Pid::from_child(&self.parent);
            evidence.escalation = match kill_process_group(group, Signal::KILL) {
                Ok(()) => Escalation::Sent,
                Err(e) => Escalation::Failed(io::Error::from(e).kind()),
            };
        }
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // Independent fixture teardown. No signals or workspace effects.
        drop(self.parent.stdin.take());
        let _ = self.link.shutdown(Shutdown::Both);
        if !self.lost {
            let start = Instant::now();
            while start.elapsed() < CONFIRM && matches!(self.parent.try_wait(), Ok(None)) {
                thread::sleep(POLL);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revocation_after_a_busy_exec_blocks_the_retry() {
        let mut approvals = [true, false].into_iter();
        let mut attempts = 0;
        let result = spawn(
            || approvals.next().unwrap(),
            || {
                attempts += 1;
                Err(io::ErrorKind::ExecutableFileBusy.into())
            },
        );
        assert_eq!(result.unwrap_err(), Error::Denied);
        assert_eq!(attempts, 1);
    }

    #[test]
    fn permission_failure_never_retries() {
        let mut attempts = 0;
        let result = spawn(
            || true,
            || {
                attempts += 1;
                Err(io::ErrorKind::PermissionDenied.into())
            },
        );
        assert_eq!(
            result.unwrap_err(),
            Error::Spawn(io::ErrorKind::PermissionDenied)
        );
        assert_eq!(attempts, 1);
    }
}
