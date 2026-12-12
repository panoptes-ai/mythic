// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use crate::report::{Finding, Report};
use jsonschema::{ValidationError, error::ValidationErrorKind};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const RECORD: &str = include_str!("../../../docs/spec/mythic-format/v0/schema/record.json");
const REQUEST: &str = include_str!("../../../docs/spec/mythic-execution/v0/schema/request.json");
const OFFER: &str = include_str!("../../../docs/spec/mythic-execution/v0/schema/offer.json");

const REFERENCES: &[&str] = &[
    "/subject",
    "/object",
    "/operation",
    "/compensates",
    "/superseded_by",
    "/adoption/reference",
    "/adoption/delegation",
    "/authority",
    "/evidence",
];

#[derive(Clone, Copy)]
pub enum Mode {
    Records,
    Request,
    Offer,
}

fn schema_error(root: &str, mode: Mode, error: ValidationError<'_>) -> Finding {
    // Only expose paths and keywords from the embedded schemas. Error
    // messages can contain arbitrary input values or unknown key names.
    let mut path = error.instance_path().to_string();
    if let ValidationErrorKind::Required { property } = error.kind()
        && let Some(name) = property.as_str()
    {
        path.push('/');
        path.push_str(name);
    }
    let code = if REFERENCES.iter().any(|field| {
        path == *field
            || path
                .strip_prefix(field)
                .is_some_and(|tail| tail.starts_with('/'))
    }) {
        "invalid_reference"
    } else {
        match mode {
            Mode::Request => "invalid_request",
            Mode::Offer => "invalid_offer",
            Mode::Records => "invalid_record",
        }
    };
    Finding::new(
        code,
        format!("{root}{path}"),
        json!({"rule":error.kind().keyword()}),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Key<'a> {
    id: &'a str,
    revision: i64,
}

impl<'a> Key<'a> {
    fn from_validated(value: &'a Value) -> Result<Self, Finding> {
        Ok(Self {
            id: value["id"].as_str().ok_or("schema_error")?,
            revision: value["revision"].as_i64().ok_or("schema_error")?,
        })
    }

    fn fields(self) -> Value {
        json!({"id":self.id, "revision":self.revision})
    }
}

// Each key is either absent, unique (including identical replays) or
// conflicted. Once conflicted, no later replay can make it unique.
#[derive(Default)]
struct Index<'a> {
    kinds: BTreeMap<&'a str, Option<&'a Value>>,
    records: BTreeMap<Key<'a>, Option<&'a Value>>,
}

fn remember<'a, K: Ord>(map: &mut BTreeMap<K, Option<&'a Value>>, key: K, value: &'a Value) {
    map.entry(key)
        .and_modify(|old| {
            if *old != Some(value) {
                *old = None;
            }
        })
        .or_insert(Some(value));
}

impl Index<'_> {
    fn conflict(&self, key: Key<'_>) -> Option<&'static str> {
        if matches!(self.kinds.get(key.id), Some(None)) {
            Some("identity_kind_conflict")
        } else if matches!(self.records.get(&key), Some(None)) {
            Some("revision_conflict")
        } else {
            None
        }
    }

    fn references(&self, report: &mut Report, path: &str, item: &Value) -> Result<(), Finding> {
        for field in REFERENCES {
            let Some(target) = item.pointer(field) else {
                continue;
            };
            let key = Key::from_validated(target)?;
            let code = if self.conflict(key).is_some() {
                "conflicting_reference"
            } else if self.records.contains_key(&key) {
                "resolved_reference"
            } else {
                "unknown_reference"
            };
            report
                .results
                .push(Finding::new(code, format!("{path}{field}"), key.fields()));
        }
        Ok(())
    }
}

pub fn inspect(mode: Mode, input: &Value) -> Result<Report, Finding> {
    let (schema, version, items) = match mode {
        Mode::Records => (
            RECORD,
            "schema_version",
            input.as_array().ok_or("expected_array")?.as_slice(),
        ),
        Mode::Request => (REQUEST, "version", std::slice::from_ref(input)),
        Mode::Offer => (OFFER, "version", std::slice::from_ref(input)),
    };
    let schema = serde_json::from_str(schema).map_err(|_| "schema_error")?;
    let validator = jsonschema::validator_for(&schema).map_err(|_| "schema_error")?;
    let mut report = Report {
        valid: true,
        results: Vec::new(),
    };
    let mut index = Index::default();
    let mut records = Vec::new();

    // Index only validated records before resolving any references.
    for (i, item) in items.iter().enumerate() {
        let path = if matches!(mode, Mode::Records) {
            format!("/{i}")
        } else {
            String::new()
        };
        if let Some(v) = item.get(version).and_then(Value::as_i64)
            && v != 0
        {
            report.reject(Finding::new(
                "unsupported_version",
                format!("{path}/{version}"),
                json!({"version":v}),
            ));
        } else if let Err(error) = validator.validate(item) {
            report.reject(schema_error(&path, mode, error));
        } else if matches!(mode, Mode::Records) {
            let key = Key::from_validated(item)?;
            remember(&mut index.kinds, key.id, &item["kind"]);
            remember(&mut index.records, key, item);
            records.push((path, key, item));
        } else {
            let code = if matches!(mode, Mode::Request) {
                "request"
            } else {
                "offer"
            };
            report.results.push(Finding::new(
                code,
                "",
                json!({"version":0, "effect":item["effect"]}),
            ));
            index.references(&mut report, "", item)?;
        }
    }

    for (path, key, item) in records {
        if let Some(code) = index.conflict(key) {
            report.reject(Finding::new(code, path, key.fields()));
            continue;
        }
        let mut fields = key.fields();
        fields["version"] = json!(0);
        for name in ["kind", "lifecycle", "predicate"] {
            if let Some(value) = item.get(name) {
                fields[name] = value.clone();
            }
        }
        report.results.push(Finding::new("record", &path, fields));
        if let Some(availability) = item.get("availability") {
            let code = match availability.as_str() {
                Some("unavailable") => "unavailable_evidence",
                Some("redacted") => "redacted_evidence",
                _ => "available_evidence",
            };
            report.results.push(Finding::new(
                code,
                format!("{path}/availability"),
                json!({"verification":item["verification"]}),
            ));
        }
        index.references(&mut report, &path, item)?;
    }
    Ok(report)
}
