// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod host;

fn main() -> std::process::ExitCode {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        host::run()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        eprintln!(
            "Mythic's desktop foundation targets macOS and Linux only. See docs/development/desktop.md."
        );
        std::process::ExitCode::FAILURE
    }
}
