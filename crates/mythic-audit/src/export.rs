// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

use crate::{
    AuditError, Checkpoint, DecisionResult, Entry, History, Id, Integrity, Observation, Outcome,
    Reference, Verification,
};
use serde::{Serialize, Serializer};
use std::ops::Range;

/// A bounded page and the coverage of the store it came from.
/// Serialize the page itself for the audit view or use `portable_json` for FMT-01.
#[derive(Debug, Serialize)]
pub struct Export {
    pub verification: Verification,
    pub offset: u32,
    entries: Vec<Entry>,
}

impl History {
    /// Export a zero-based, half-open range of up to 256 covered entries.
    /// Check the exact bytes read for this page in the same pass over the prefix.
    pub fn export(&mut self, trusted: Checkpoint, range: Range<u32>) -> Result<Export, AuditError> {
        let count = range
            .end
            .checked_sub(range.start)
            .ok_or(AuditError::Limit)?;
        if count > 256 || range.end > trusted.count() {
            return Err(AuditError::Limit);
        }
        let mut entries = Vec::with_capacity(count as usize);
        let verification = self.scan(Some(trusted), |index, frame| {
            if range.contains(&index) {
                let entry: Entry =
                    serde_json::from_slice(frame).map_err(|_| AuditError::InvalidEntry)?;
                entry.validate()?;
                entries.push(entry);
            }
            Ok(())
        })?;
        if !matches!(
            verification.integrity,
            Integrity::Verified | Integrity::VerifiedPrefix
        ) {
            return Err(AuditError::Unverified);
        }
        Ok(Export {
            verification,
            offset: range.start,
            entries,
        })
    }
}

impl Export {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Produce a partial v0 array. All payloads are redacted, even for independent
    /// checks. Reject conflicting revisions in this page. Use the inspector
    /// when combining records from different pages or histories.
    pub fn portable_json(&self) -> Result<Vec<u8>, AuditError> {
        // At most 256 entries. Preserve exact replays without building an index.
        for (index, entry) in self.entries.iter().enumerate() {
            if self.entries[..index]
                .iter()
                .any(|prior| prior.record == entry.record && prior != entry)
            {
                return Err(AuditError::RevisionConflict);
            }
        }
        let mut bytes = Vec::new();
        serde_json::Serializer::new(&mut bytes)
            .collect_seq(self.entries.iter().map(Portable::from))
            .map_err(|_| AuditError::InvalidEntry)?;
        Ok(bytes)
    }
}

// Use a separate allowlist so new internal fields cannot silently become public.
#[derive(Serialize)]
struct Portable<'a> {
    schema_version: u8,
    id: Id,
    revision: u32,
    kind: &'static str,
    operation: Reference,
    text: &'static str,
    observed_at: &'a str,
    classification: &'static str,
    lifecycle: &'static str,
    sources: [(); 0],
    availability: &'static str,
    verification: &'static str,
}

impl<'a> From<&'a Entry> for Portable<'a> {
    fn from(entry: &'a Entry) -> Self {
        let text = match entry.observation {
            Observation::DecisionOnly => match entry.decision.result() {
                DecisionResult::Allowed => "Host allowed the operation",
                DecisionResult::Denied => "Host denied the operation",
                DecisionResult::Unsupported => "Host reported unsupported restrictions",
            },
            Observation::ProviderClaim(Outcome::Success) => "Provider reported success",
            Observation::ProviderClaim(Outcome::Failure) => "Provider reported failure",
            Observation::ProviderClaim(Outcome::Cancelled) => "Provider reported cancellation",
            Observation::ProviderClaim(Outcome::Unknown) => "Provider reported an unknown outcome",
            Observation::LocalProcess(Outcome::Success) => "Local process succeeded",
            Observation::LocalProcess(Outcome::Failure) => "Local process failed",
            Observation::LocalProcess(Outcome::Cancelled) => "Local process was cancelled",
            Observation::LocalProcess(Outcome::Unknown) => "Local process outcome is unknown",
            Observation::IndependentCheck(Outcome::Success) => "Independent check passed",
            Observation::IndependentCheck(Outcome::Failure) => "Independent check failed",
            Observation::IndependentCheck(Outcome::Cancelled) => "Independent check was cancelled",
            Observation::IndependentCheck(Outcome::Unknown) => {
                "Independent check outcome is unknown"
            }
        };
        Self {
            schema_version: 0,
            id: entry.record.id,
            revision: entry.record.revision,
            kind: "evidence",
            operation: entry.operation,
            text,
            observed_at: entry.observed_at.as_str(),
            classification: "explicit",
            lifecycle: "proposed",
            sources: [],
            availability: "redacted",
            verification: "unknown",
        }
    }
}
