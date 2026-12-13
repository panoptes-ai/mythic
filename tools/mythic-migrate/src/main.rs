// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Offline, fixture-only migration of portable records.
mod decode;
mod plan;
mod storage;

use plan::{FIXTURE, PRODUCTION};
use std::{
    env,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};
use storage::Output;

const MAX_BYTES: usize = 1 << 20;
const USAGE: &str = "Usage: mythic-migrate transitions
       mythic-migrate dry-run --fixture INPUT
       mythic-migrate apply --fixture INPUT BUNDLE --plan DIGEST
       mythic-migrate verify --fixture BUNDLE --plan DIGEST
       mythic-migrate restore --fixture BUNDLE TARGET --plan DIGEST

Use fresh names in the current directory for BUNDLE and TARGET.
Keep the plan digest from dry-run for verification and recovery.";

#[derive(Debug)]
enum Error {
    Rejected(&'static str),
    Operational(&'static str),
}

impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        Self::Operational("filesystem_error")
    }
}

impl From<rustix::io::Errno> for Error {
    fn from(err: rustix::io::Errno) -> Self {
        io::Error::from(err).into()
    }
}

fn run(args: &[&str]) -> Result<String, Error> {
    match args {
        ["--help"] => Ok(USAGE.into()),
        ["transitions"] => Ok(format!(
            "Production transitions: {}\nFixture only (--fixture): {} -> v{}\nRestore with mythic-migrate restore --fixture BUNDLE TARGET --plan DIGEST",
            PRODUCTION.len(),
            FIXTURE.source,
            FIXTURE.target
        )),
        ["dry-run", "--fixture", input] => {
            let plan = FIXTURE.plan(storage::input(Path::new(input))?)?;
            Ok(plan.preview())
        }
        ["apply", "--fixture", input, name, "--plan", expected] => {
            let plan = FIXTURE
                .plan(storage::input(Path::new(input))?)?
                .reviewed(expected)?;
            Output::Bundle(&plan).publish(name)?;
            Ok("Published records.json, original.json and manifest.json".into())
        }
        ["verify", "--fixture", name, "--plan", expected] => {
            storage::recover(name, expected)?;
            Ok("Verified original, converted records and manifest".into())
        }
        ["restore", "--fixture", name, target, "--plan", expected] => {
            let plan = storage::recover(name, expected)?;
            Output::Original(&plan.original).publish(target)?;
            Ok("Restored original bytes".into())
        }
        _ => Err(Error::Operational(USAGE)),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).take(7).collect();
    let args = args
        .iter()
        .map(|arg| arg.to_str())
        .collect::<Option<Vec<_>>>();
    let (message, status) = match args.as_deref().map_or(Err(Error::Operational(USAGE)), run) {
        Ok(report) => (report, 0),
        Err(Error::Rejected(reason)) => (reason.into(), 1),
        Err(Error::Operational(reason)) => (reason.into(), 2),
    };
    if message.len() >= 512 * 1024 || writeln!(io::stdout().lock(), "{message}").is_err() {
        return ExitCode::from(2);
    }
    ExitCode::from(status)
}
