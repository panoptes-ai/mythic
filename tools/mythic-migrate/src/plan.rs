// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! The production registry is deliberately empty. Only an explicit fixture
//! request can select the reversible synthetic transition.

use crate::{
    Error::{self, Operational, Rejected},
    decode,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const SCHEMA: &str = include_str!("../../../docs/spec/mythic-format/v0/schema/record.json");
pub const PRODUCTION: &[Transition] = &[];
pub const FIXTURE: Transition = Transition {
    source: "fixture-a",
    target: 0,
    rename: ("statement", "text"),
};

pub struct Transition {
    pub source: &'static str,
    pub target: u32,
    rename: (&'static str, &'static str),
}

pub struct Plan {
    pub original: Vec<u8>,
    pub records: Vec<u8>,
    manifest: Value,
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

impl Transition {
    pub fn plan(&self, original: Vec<u8>) -> Result<Plan, Error> {
        let mut batch = decode::batch(&original)?;
        let (from, to) = self.rename;
        for item in &mut batch {
            let record = item.as_object_mut().ok_or(Rejected("invalid_record"))?;
            let version = record
                .get_mut("schema_version")
                .ok_or(Rejected("missing_version"))?;
            if version.as_str() != Some(self.source) {
                return Err(Rejected("unsupported_version"));
            }
            *version = Value::from(self.target);
            if record.contains_key(to) {
                return Err(Rejected("field_collision"));
            }
            let statement = record.remove(from).ok_or(Rejected("missing_statement"))?;
            record.insert(to.into(), statement);
        }
        validate(&batch)?;
        let records = serde_json::to_vec(&batch).map_err(|_| Operational("encoding_failed"))?;
        if records.len() > crate::MAX_BYTES {
            return Err(Rejected("output_too_large"));
        }

        // The preview is also the recovery manifest. Commit to the rule,
        // schema and both byte streams without printing any record content.
        let manifest = json!({
            "manifest_version": 1,
            "mode": "fixture",
            "schema": digest(SCHEMA.as_bytes()),
            "original.json": digest(&original),
            "records.json": digest(&records),
            "record_count": batch.len(),
            "changes_per_record": {
                "schema_version": {"from": self.source, "to": self.target},
                "rename": {"from": from, "to": to}
            }
        });
        Ok(Plan {
            original,
            records,
            manifest,
        })
    }
}

// Compare entire normalized records. Unknown references in a partial export
// remain exactly as supplied and never trigger a lookup.
fn validate(batch: &[Value]) -> Result<(), Error> {
    let schema = serde_json::from_str(SCHEMA).map_err(|_| Operational("schema_error"))?;
    let validator = jsonschema::validator_for(&schema).map_err(|_| Operational("schema_error"))?;
    let mut kinds = BTreeMap::new();
    let mut revisions = BTreeMap::new();
    for item in batch {
        if !validator.is_valid(item) {
            return Err(Rejected("invalid_record"));
        }
        let id = item["id"].as_str().ok_or(Operational("schema_error"))?;
        let revision = item["revision"]
            .as_i64()
            .ok_or(Operational("schema_error"))?;
        let kind = &item["kind"];
        if kinds.insert(id, kind).is_some_and(|prior| prior != kind) {
            return Err(Rejected("identity_kind_conflict"));
        }
        if revisions
            .insert((id, revision), item)
            .is_some_and(|prior| prior != item)
        {
            return Err(Rejected("revision_conflict"));
        }
    }
    Ok(())
}

impl Plan {
    pub fn manifest_bytes(&self) -> Vec<u8> {
        format!("{:#}\n", self.manifest).into_bytes()
    }

    pub fn preview(&self) -> String {
        let report = json!({"plan": digest(&self.manifest_bytes()), "manifest": self.manifest});
        format!("{report:#}")
    }

    pub fn reviewed(self, expected: &str) -> Result<Self, Error> {
        if digest(&self.manifest_bytes()) != expected {
            return Err(Rejected("plan_mismatch"));
        }
        Ok(self)
    }
}
