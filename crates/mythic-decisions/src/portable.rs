// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! One-way v0 projection. Keep the allowlist independent of domain structs.

use super::{
    Change, Content, Decisions, Error, Event, Id, Lifecycle, Origin, Reference, Revision, Source,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt::Write;

impl Decisions {
    /// Export a complete batch only if the trusted host clears the exact projection
    /// for this destination (including IDs, digests, timestamps and derived text).
    /// No partial bytes are released on conflict, denial or inspector limits.
    pub fn portable_json(&self, screen: impl FnOnce(&[Value]) -> bool) -> Result<Vec<u8>, Error> {
        let mut records = Vec::new();
        let mut sources = Vec::new();
        for revision in &self.revisions {
            if self.has_conflict(revision) {
                return Err(Error::Conflict);
            }
            let source = &revision.source;
            let mut decision = revision.decision();
            let mut evidence = source.evidence_record();
            if let Content::Excerpt(excerpt) = &source.content {
                let mut digest = String::from("sha256:");
                for byte in Sha256::digest(excerpt.as_bytes()) {
                    write!(digest, "{byte:02x}").map_err(|_| Error::InvalidInput)?;
                }
                evidence["content_id"] = json!(digest);
                decision["sources"] = json!([{
                    "reference": reference_text(source.evidence)?,
                    "content_id": digest
                }]);
            }
            records.push(decision);
            if !sources.contains(&source.evidence) {
                records.push(evidence);
                sources.push(source.evidence);
            }
            records.push(revision.relationship(self.user)?);
        }
        if !screen(&records) {
            return Err(Error::Denied);
        }
        let bytes = serde_json::to_vec(&records).map_err(|_| Error::InvalidInput)?;
        if bytes.len() > 1_048_576 {
            return Err(Error::Limit);
        }
        Ok(bytes)
    }
}

fn urn(id: Id) -> Result<String, Error> {
    match json!(id) {
        Value::String(urn) => Ok(urn),
        _ => Err(Error::InvalidInput),
    }
}

fn reference_text(reference: Reference) -> Result<String, Error> {
    Ok(format!(
        "{} revision {}",
        urn(reference.id)?,
        reference.revision
    ))
}

impl Source {
    fn evidence_record(&self) -> Value {
        let availability = match self.content {
            Content::Excerpt(_) => "available",
            Content::Redacted => "redacted",
            Content::Unavailable => "unavailable",
        };
        let text = match self.event {
            Event::Message => "Selected message",
            Event::DirectAction => "Selected direct action",
            Event::Execution => "Selected execution event",
        };
        json!({
            "schema_version": 0, "kind": "evidence", "id": self.evidence.id,
            "revision": self.evidence.revision, "observed_at": self.observed_at,
            "text": text, "classification": "explicit", "lifecycle": "proposed",
            "sources": [], "availability": availability, "verification": "unknown"
        })
    }
}

impl Revision {
    fn observed_at(&self) -> &str {
        self.authorization
            .as_ref()
            .map_or(&self.source.observed_at, |a| &a.observed_at)
            .as_str()
    }

    fn decision(&self) -> Value {
        let classification = match self.origin {
            Origin::Human => "explicit",
            Origin::Suggestion { .. } => "inferred",
        };
        let lifecycle = match self.lifecycle() {
            Lifecycle::Proposed => "proposed",
            Lifecycle::Accepted => "accepted",
            Lifecycle::Rejected => "rejected",
            Lifecycle::Superseded => "superseded",
        };
        let mut record = json!({
            "schema_version": 0, "kind": "decision", "id": self.reference.id,
            "revision": self.reference.revision, "observed_at": self.observed_at(),
            "text": self.intent.statement, "classification": classification,
            "lifecycle": lifecycle, "sources": []
        });
        match (self.change, &self.authorization) {
            (Change::Adopted, Some(auth)) => {
                record["adoption"] = match auth.delegation {
                    Some(grant) => json!({
                        "actor": auth.actor, "basis": "delegated-authority",
                        "reference": auth.provenance, "delegation": grant.reference
                    }),
                    None => json!({
                        "actor": auth.actor, "basis": "explicit-adoption", "reference": auth.provenance
                    }),
                };
            }
            (Change::Superseded(replacement), _) => record["superseded_by"] = json!(replacement),
            _ => {}
        }
        record
    }

    // v0 has no structured fields for attribution or rationale. Use ordinary
    // relationship prose, quoting user text so it cannot introduce new lines.
    fn relationship(&self, user: Id) -> Result<Value, Error> {
        let action = match self.change {
            Change::Captured => "Captured",
            Change::Adopted => "Adopted",
            Change::Rejected => "Rejected",
            Change::Amended => "Intent amended",
            Change::AttributionCorrected => "Attribution corrected",
            Change::Superseded(_) => "Superseded",
        };
        let initiator = match self.origin {
            Origin::Human => user,
            Origin::Suggestion { agent, .. } => agent,
        };
        let mut lines = vec![
            format!("Captured by {}", urn(initiator)?),
            format!("Attributed to {}", urn(self.attributed_to)?),
            format!("Scope {}", reference_text(self.scope)?),
        ];
        if matches!(
            self.origin,
            Origin::Suggestion {
                ambiguous: true,
                ..
            }
        ) {
            lines.push("Ambiguous suggestion".into());
        }
        if let Some(audit) = self.source.audit {
            lines.push(format!("Audit observation {}", reference_text(audit)?));
        }
        if let Some(auth) = &self.authorization {
            lines.push(format!("{action} by {}", urn(auth.actor)?));
            lines.push(format!(
                "Action provenance {}",
                reference_text(auth.provenance)?
            ));
            if let Some(grant) = auth.delegation {
                lines.push(format!("Responsible user {}", urn(grant.responsible_user)?));
                lines.push(format!(
                    "Effective contract {}",
                    reference_text(grant.contract)?
                ));
            }
        }
        if let Some(reason) = &self.intent.rationale {
            lines.push(format!("Rationale {}", json!(reason)));
        }
        for alternative in &self.intent.alternatives {
            lines.push(format!("Alternative {}", json!(alternative)));
        }
        Ok(json!({
            "schema_version": 0, "kind": "relationship", "id": self.link,
            "revision": self.reference.revision, "observed_at": self.observed_at(),
            "text": lines.join("\n"), "classification": "explicit", "lifecycle": "proposed",
            "sources": [], "subject": self.source.evidence, "predicate": "supports",
            "object": self.reference
        }))
    }
}
