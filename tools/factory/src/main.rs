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
        Repo::discover().and_then(|repo| app::run(&repo, args))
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
