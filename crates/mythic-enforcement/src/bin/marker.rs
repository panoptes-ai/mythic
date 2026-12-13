// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Single-threaded trusted bootstrap for the disposable SEC-02 profile.
//! Exit status is the entire protocol. There is no command or file input.

use std::fs::OpenOptions;
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, TcpStream};
use std::process::{Command, ExitCode};

use rustix::process::{Resource, Rlimit, setrlimit};

#[cfg(target_os = "macos")]
fn confine() -> bool {
    seatbelt_rs::Sandbox::deny_by_default().init().is_ok()
}

#[cfg(target_os = "linux")]
fn confine() -> bool {
    use seccompiler::{BpfProgram, SeccompAction, SeccompFilter};

    let Ok(arch) = std::env::consts::ARCH.try_into() else {
        return false;
    };
    let Ok(filter) = SeccompFilter::new(
        [(libc::SYS_exit, vec![]), (libc::SYS_exit_group, vec![])].into(),
        SeccompAction::Errno(libc::EPERM.unsigned_abs()),
        SeccompAction::Allow,
        arch,
    ) else {
        return false;
    };
    let Ok(program) = BpfProgram::try_from(filter) else {
        return false;
    };
    seccompiler::apply_filter_all_threads(&program).is_ok()
}

fn denied<T>(result: io::Result<T>) -> bool {
    result.is_err_and(|error| error.kind() == ErrorKind::PermissionDenied)
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(port) = args.next().and_then(|p| p.to_str()?.parse::<u16>().ok()) else {
        return ExitCode::FAILURE;
    };
    if port == 0 || args.next().is_some() || close_fds::iter_open_fds(3).next().is_some() {
        return ExitCode::FAILURE;
    }

    for (resource, limit) in [
        (Resource::Core, 0),
        (Resource::Cpu, 2),
        (Resource::Nofile, 16),
        (Resource::Fsize, 0),
    ] {
        let bound = Rlimit {
            current: Some(limit),
            maximum: Some(limit),
        };
        if setrlimit(resource, bound).is_err() {
            return ExitCode::FAILURE;
        }
    }

    // Never probe outside confinement. Require actual denials, including when
    // controls change between profile verification and a subsequent launch.
    if confine()
        && denied(OpenOptions::new().write(true).open("canary"))
        && denied(std::fs::File::open("canary"))
        && denied(TcpStream::connect((Ipv4Addr::LOCALHOST, port)))
        && denied(Command::new("/usr/bin/true").status())
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
