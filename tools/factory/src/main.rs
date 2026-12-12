// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use clap::Parser;
use mythic_factory::{
    app::{self, Args, Operation},
    git::Repo,
    roadmap,
};

fn main() {
    let args = Args::parse();
    let result = if args.operation == Operation::ValidateRoadmap {
        roadmap::validate(&args.root)
    } else {
        Repo::discover().and_then(|repo| {
            let operation = args.operation;
            let result = app::run(&repo, args)?;
            // Never retry a committed transition because its Project projection failed.
            // Actions uses a separate step with organization Project access.
            if matches!(
                operation,
                Operation::Claim | Operation::Release | Operation::Recover | Operation::Expand
                    | Operation::Integrate | Operation::Unintegrate | Operation::Complete
                    | Operation::ReconcileMerge
            ) && std::env::var_os("GITHUB_ACTIONS").is_none()
            {
                if let Err(error) = repo.sync_project(true) {
                    eprintln!("Factory command succeeded. Project sync failed: {error:#}. Retry sync-project --apply.");
                }
            }
            Ok(result)
        })
    };
    match result {
        Ok(result) => println!(
            "{}",
            serde_json::to_string_pretty(&result).expect("JSON value serialization")
        ),
        Err(error) => {
            eprintln!("Factory denied: {error:#}");
            std::process::exit(1);
        }
    }
}
