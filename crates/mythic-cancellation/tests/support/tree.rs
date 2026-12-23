// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Disposable two-process fixture. The only child is another copy of this image.

use std::{
    io::{self, Read, Write},
    process::{Command, ExitCode, Stdio},
    thread,
    time::{Duration, Instant},
};

use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    io::fcntl_dupfd_cloexec,
    process::{Resource, Rlimit, setrlimit, setsid},
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn run() -> io::Result<()> {
    if close_fds::iter_open_fds(3).next().is_some() || std::env::args_os().len() != 2 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for (resource, limit) in [
        (Resource::Core, 0),
        (Resource::Cpu, 2),
        (Resource::Nofile, 32),
        (Resource::Fsize, 0),
    ] {
        setrlimit(
            resource,
            Rlimit {
                current: Some(limit),
                maximum: Some(limit),
            },
        )?;
    }
    match std::env::args_os()
        .nth(1)
        .as_deref()
        .and_then(|arg| arg.to_str())
    {
        Some("leaf") => leaf(false),
        Some("ignore") => leaf(true),
        Some(mode @ ("cooperate" | "parent-first" | "disconnect" | "stall")) => parent(mode),
        _ => Err(io::ErrorKind::InvalidInput.into()),
    }
}

// Even a wedged or absent host cannot keep a helper waiting indefinitely.
fn ready(fd: &impl std::os::fd::AsFd) -> io::Result<bool> {
    let timeout = Timespec {
        tv_sec: 12,
        tv_nsec: 0,
    };
    Ok(poll(&mut [PollFd::new(fd, PollFlags::IN)], Some(&timeout))? == 1)
}

fn leaf(ignore: bool) -> io::Result<()> {
    let mut link = io::stdout().lock();
    link.write_all(&std::process::id().to_be_bytes())?;
    link.flush()?;
    // An unresponsive leaf ignores its parent's pipe. Its independent
    // teardown socket remains open even after the parent exits.
    if ignore {
        ready(&link)?;
    } else if !ready(&io::stdin())? || io::stdin().read(&mut [0])? != 1 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(())
}

fn parent(mode: &str) -> io::Result<()> {
    setsid()?;
    let mut leaf = Command::new(std::env::current_exe()?)
        .arg(if mode == "cooperate" {
            "leaf"
        } else {
            "ignore"
        })
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::from(fcntl_dupfd_cloexec(io::stderr(), 3)?))
        .stderr(Stdio::null())
        .spawn()?;
    let mut request = [0];
    if ready(&io::stdin())? && io::stdin().read(&mut request)? == 1 && request == *b"C" {
        if mode == "stall" {
            ready(&io::stdin())?;
        } else {
            leaf.stdin
                .take()
                .ok_or(io::ErrorKind::BrokenPipe)?
                .write_all(b"C")?;
            if mode != "disconnect" {
                io::stdout().write_all(b"A")?;
                io::stdout().flush()?;
            }
            if mode != "cooperate" {
                // Exercise real reparenting. The host still owns the session.
                return Ok(());
            }
        }
    }
    drop(leaf.stdin.take());
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) {
        if let Some(status) = leaf.try_wait()? {
            return if status.success() {
                Ok(())
            } else {
                Err(io::ErrorKind::Other.into())
            };
        }
        thread::sleep(Duration::from_millis(3));
    }
    Err(io::ErrorKind::TimedOut.into())
}
