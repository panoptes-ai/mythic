// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use serde_json::Value;
use std::{collections::BTreeMap, fs, io::Read, path::Path};

const SCHEMA: &str = include_str!("../../../docs/spec/mythic-format/v0/schema/record.json");

fn read(path: &Path) -> Result<Value, String> {
    // Reject inspected final-component symlinks; trusted fixtures must stay stable.
    // Read at most 1 MiB; JSON parser bounds nesting.
    let metadata = fs::symlink_metadata(path).map_err(|_| "metadata")?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err("file-type".into());
    }
    let file = fs::File::open(path).map_err(|_| "open")?;
    let mut bytes = Vec::new();
    file.take(1_048_577)
        .read_to_end(&mut bytes)
        .map_err(|_| "read")?;
    if bytes.len() > 1_048_576 {
        return Err("size".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "json".into())
}

// JSON Schema integers are mathematical values: 1, 1.0 and 1e0 are equal.
// Normalize bounded integral numbers throughout records, including references,
// so both conflict keys and idempotent replay comparisons use the same meaning.
fn normalize_integers(value: &mut Value) {
    match value {
        Value::Number(number) => {
            if let Some(n) = number.as_f64()
                && n.is_finite()
                && n.fract() == 0.0
                && (-2_147_483_648.0..=2_147_483_647.0).contains(&n)
                && let Ok(integer) = format!("{n:.0}").parse::<i64>()
            {
                *number = integer.into();
            }
        }
        Value::Array(values) => values.iter_mut().for_each(normalize_integers),
        Value::Object(fields) => fields.values_mut().for_each(normalize_integers),
        _ => {}
    }
}

fn validate(records: &[Value], validator: &jsonschema::Validator) -> &'static str {
    let mut revisions = BTreeMap::new();
    let mut kinds = BTreeMap::new();
    let mut normalized = records.to_vec();
    normalized.iter_mut().for_each(normalize_integers);
    for record in &normalized {
        if record
            .get("schema_version")
            .is_some_and(|v| v != &Value::from(0))
        {
            return "unsupported-version";
        }
        if !validator.is_valid(record) {
            return "schema";
        }
        let id = &record["id"];
        let revision = &record["revision"];
        // Schema validation establishes these string/number shapes.
        let Some(revision) = revision.as_i64() else {
            return "schema";
        };
        let key = (id.to_string(), revision);
        if revisions
            .insert(key, record)
            .is_some_and(|prior| prior != record)
        {
            return "conflict";
        }
        if kinds
            .insert(id.to_string(), &record["kind"])
            .is_some_and(|prior| prior != &record["kind"])
        {
            return "conflict";
        }
    }
    "valid"
}

fn run(root: &Path) -> Result<usize, String> {
    let schema: Value = serde_json::from_str(SCHEMA).map_err(|_| "schema JSON")?;
    let validator = jsonschema::validator_for(&schema).map_err(|_| "schema compilation")?;
    let mut count = 0;
    for category in ["valid", "invalid"] {
        let mut paths = fs::read_dir(root.join(category))
            .map_err(|_| "fixture directory")?
            .take(257)
            .map(|entry| {
                entry
                    .map(|e| e.path())
                    .map_err(|_| "directory entry".to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        if paths.is_empty() || paths.len() > 256 {
            return Err("fixture count".into());
        }
        for path in paths {
            let fixture = read(&path)?;
            let records = fixture["records"].as_array().ok_or("records")?;
            if records.is_empty() || records.len() > 256 {
                return Err("record count".into());
            }
            let actual = validate(records, &validator);
            let expected = fixture["expected"].as_str().ok_or("expected")?;
            if (category == "valid") != (expected == "valid") || actual != expected {
                return Err(format!(
                    "{}: expected {expected}, got {actual}",
                    path.display()
                ));
            }
            let encoded = serde_json::to_vec(records).map_err(|_| "encode")?;
            let decoded: Vec<Value> = serde_json::from_slice(&encoded).map_err(|_| "decode")?;
            if decoded != *records {
                return Err("round-trip".into());
            }
            count += 1;
        }
    }
    Ok(count)
}

fn main() {
    let root = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mythic-format/v0")
        });
    match run(&root) {
        Ok(count) => println!("{count} fixture outcomes and round-trips verified"),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn misclassifying_a_fixture_fails_the_suite() {
        let root = std::env::temp_dir().join(format!("mythic-format-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for category in ["valid", "invalid"] {
            fs::create_dir(root.join(category)).unwrap();
        }
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mythic-format/v0");
        fs::copy(
            source.join("valid/proposal.json"),
            root.join("valid/proposal.json"),
        )
        .unwrap();
        let mut fixture = read(&source.join("invalid/future-version.json")).unwrap();
        fixture["expected"] = Value::from("schema");
        fs::write(
            root.join("invalid/future.json"),
            serde_json::to_vec(&fixture).unwrap(),
        )
        .unwrap();
        assert!(run(&root).unwrap_err().contains("got unsupported-version"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn future_records_are_not_modified() {
        let schema: Value = serde_json::from_str(SCHEMA).unwrap();
        let validator = jsonschema::validator_for(&schema).unwrap();
        let fixture = read(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/mythic-format/v0/invalid/future-version.json"),
        )
        .unwrap();
        let records = fixture["records"].as_array().unwrap();
        let before = records.clone();
        assert_eq!(validate(records, &validator), "unsupported-version");
        assert_eq!(records, &before);
    }
}
