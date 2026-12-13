// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! The entire shared surface. No backend-defined strings or error chains.

use std::{fmt, num::NonZeroU64};

/// Provider observation for one attempt. Only report expiry on explicit evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Login {
    /// The provider confirmed authentication for this purpose.
    Authenticated,
    /// Confirmed absence of login.
    SignedOut,
    /// Provider requires reauthentication.
    Expired,
    /// Unlock the provider's store before a fresh attempt.
    Locked,
    /// Restore the store or service before a fresh attempt.
    Unavailable,
    /// Ambiguous failure, lost response or unrecognized status.
    Unknown,
}

impl fmt::Display for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Authenticated => "authenticated",
            Self::SignedOut => "signed-out",
            Self::Expired => "expired",
            Self::Locked => "locked",
            Self::Unavailable => "unavailable",
            Self::Unknown => "unknown",
        })
    }
}

/// The only fields for persistence and export. No live handle or authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub(crate) reference: NonZeroU64,
    pub(crate) login: Login,
}

impl Record {
    /// Public host label, scoped to its issuing host.
    pub fn reference(self) -> NonZeroU64 {
        self.reference
    }

    /// Historical observation, never proof of current sign-in.
    pub fn login(self) -> Login {
        self.login
    }
}

impl fmt::Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "reference={} login={}", self.reference, self.login)
    }
}

/// Discard the entire payload at ingress. No parsing, sampling or hashing.
/// Use only the resulting category for logs, persistence and export.
///
/// ```
/// use mythic_credentials::Diagnostic;
/// let event = Diagnostic::provider_error(b"untrusted detail");
/// assert_eq!(event.to_string(), "provider-error");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Diagnostic(&'static str);

impl Diagnostic {
    /// Discard provider output, including nested error details.
    pub fn provider_error(_: &[u8]) -> Self {
        Self("provider-error")
    }

    /// Discard names and values, including malformed environment data.
    pub fn environment(_: &[u8]) -> Self {
        Self("environment-output")
    }

    /// Discard the entire report, including dumps and backtraces.
    pub fn crash_report(_: &[u8]) -> Self {
        Self("crash-report")
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
