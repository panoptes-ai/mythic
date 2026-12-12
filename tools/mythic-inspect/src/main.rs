// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
mod input;
mod inspect;
mod report;

use inspect::Mode;
use report::{Finding, Report};
use std::{
    env,
    ffi::OsString,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const USAGE: &str = "Usage: mythic-inspect <inspect|request|offer> [--json] <file|->";
const MAX_OUTPUT: usize = 512 * 1024;

fn run(args: &[OsString]) -> Result<Report, Finding> {
    let (mode, path) = match args {
        [mode, path] => (mode, path),
        [mode, flag, path] if flag == "--json" => (mode, path),
        _ => return Err("usage".into()),
    };
    let mode = match mode.to_str() {
        Some("inspect") => Mode::Records,
        Some("request") => Mode::Request,
        Some("offer") => Mode::Offer,
        _ => return Err("usage".into()),
    };
    if path != "-" && path.as_encoded_bytes().starts_with(b"-") {
        return Err("usage".into());
    }
    inspect::inspect(mode, &input::read(Path::new(path))?)
}

fn print_line(text: &str, status: u8) -> ExitCode {
    if writeln!(io::stdout().lock(), "{text}").is_err() {
        return ExitCode::from(2);
    }
    ExitCode::from(status)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).take(4).collect();
    let json = args.iter().any(|arg| arg == "--json");
    if matches!(args.as_slice(), [arg] if arg == "--help") {
        return print_line(USAGE, 0);
    }
    let (report, status) = match run(&args) {
        Ok(report) => {
            let status = u8::from(!report.valid);
            (report, status)
        }
        Err(error) => {
            let status = match error.code {
                "usage" if !json => return print_line(USAGE, 2),
                "usage" | "input_error" | "schema_error" => 2,
                _ => 1,
            };
            (
                Report {
                    valid: false,
                    results: vec![error],
                },
                status,
            )
        }
    };
    let text = if json {
        let Ok(text) = serde_json::to_string(&report) else {
            return ExitCode::from(2);
        };
        text
    } else {
        report.to_string()
    };
    if text.len() >= MAX_OUTPUT {
        return print_line(
            if json {
                r#"{"valid":false,"results":[{"code":"output_too_large","path":""}]}"#
            } else {
                "Output too large"
            },
            2,
        );
    }
    print_line(&text, status)
}
