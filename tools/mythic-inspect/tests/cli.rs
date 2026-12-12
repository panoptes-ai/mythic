// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};
use std::{
    fs,
    io::Write,
    os::unix::fs::symlink,
    path::Path,
    process::{Command, Stdio},
};

const PARTIAL: &str = include_str!("../examples/partial.json");
const TRACES: &str = include_str!("../../../fixtures/mythic-execution/v0/traces.json");

fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mythic-inspect"));
    cmd.env_clear();
    cmd
}

// Run without provider configuration and compare the original file on every exit.
fn check(mode: &str, bytes: &[u8], status: i32) -> Value {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("private-input");
    fs::write(&path, bytes).unwrap();
    let output = cli()
        .current_dir(temp.path())
        .args([mode, "--json", "private-input"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stderr.is_empty());
    assert!(output.stdout.len() <= 512 * 1024);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(!text.contains("private-input"));
    let report: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(report["valid"], status == 0);
    report["results"].clone()
}

#[test]
fn partial_export_goldens() {
    for (json, expected) in [
        (false, include_str!("golden/partial.txt")),
        (true, include_str!("golden/partial.json")),
    ] {
        let mut cmd = cli();
        cmd.arg("inspect");
        if json {
            cmd.arg("--json");
        }
        let mut child = cmd
            .arg("-")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(PARTIAL.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }
}

#[test]
fn accepted_record_fixtures() {
    #[derive(Deserialize)]
    struct Case<'a> {
        expected: &'a str,
        #[serde(borrow)]
        records: &'a RawValue,
    }
    let mut checked = 0;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mythic-format/v0");
    for category in ["valid", "invalid"] {
        for entry in fs::read_dir(root.join(category)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let bytes = fs::read(&path).unwrap();
            let case: Case = serde_json::from_slice(&bytes).unwrap();
            let rows = check(
                "inspect",
                case.records.get().as_bytes(),
                i32::from(category == "invalid"),
            );
            let code = rows[0]["code"].as_str().unwrap();
            let outcome = match code {
                "record" => "valid",
                "unsupported_version" => "unsupported-version",
                "identity_kind_conflict" | "revision_conflict" => "conflict",
                "invalid_record" | "invalid_reference" => "schema",
                _ => panic!("unexpected {rows}"),
            };
            assert_eq!(case.expected, outcome, "{}", path.display());
            checked += 1;
        }
    }
    assert!(checked >= 22);
}

#[test]
fn exact_replay_and_conflicts_in_both_orders() {
    let input: Value = serde_json::from_str(PARTIAL).unwrap();
    let decision = &input[1];
    let alternate = decision
        .to_string()
        .replace("\"revision\":1", "\"revision\":0.10e1");
    check("inspect", format!("[{decision},{alternate}]").as_bytes(), 0);
    let change = alternate.replace("portable", "local");
    for pair in [
        format!("{decision},{change}"),
        format!("{change},{decision}"),
    ] {
        let rows = check("inspect", format!("[{pair}]").as_bytes(), 1);
        assert_eq!(rows[0]["code"], "revision_conflict");
        assert_eq!(rows[1]["code"], "revision_conflict");
    }
    let fractional = alternate.replace("0.10e1", "1.000000000000000001");
    assert_eq!(
        check("inspect", format!("[{fractional}]").as_bytes(), 1)[0]["code"],
        "invalid_number"
    );
}

#[test]
fn malformed_and_conflicting_targets_never_resolve() {
    let mut data: Value = serde_json::from_str(PARTIAL).unwrap();
    data[0]["object"]["revision"] = json!(0);
    let rows = check("inspect", data.to_string().as_bytes(), 1);
    assert_eq!(rows[0]["code"], "invalid_reference");
    assert_eq!(rows[0]["path"], "/0/object/revision");
    data[0]["object"]["revision"] = json!(1);
    let mut changed = data[1].clone();
    changed["text"] = json!("changed");
    data.as_array_mut().unwrap().push(changed);
    let rows = check("inspect", data.to_string().as_bytes(), 1);
    assert_eq!(rows[2]["code"], "conflicting_reference");
}

#[test]
fn envelopes_are_independent_and_inert() {
    let traces: Value = serde_json::from_str(TRACES).unwrap();
    for (mode, invalid) in [("request", "malformed"), ("offer", "best-effort")] {
        let mut message = traces["completed"][mode].clone();
        if mode == "request" {
            message["instruction"] = json!("touch private-input-copy; send PRIVATE-TEXT");
        }
        let rows = check(mode, message.to_string().as_bytes(), 0);
        assert_eq!(rows[0]["code"], mode);
        assert!(!rows.to_string().contains("PRIVATE-TEXT"));
        message["version"] = json!(1);
        assert_eq!(
            check(mode, message.to_string().as_bytes(), 1)[0]["code"],
            "unsupported_version"
        );
        let rows = check(mode, traces[invalid][mode].to_string().as_bytes(), 1);
        assert_eq!(rows[0]["code"], format!("invalid_{mode}"));
    }
}

#[test]
fn rejects_ambiguous_or_unbounded_documents() {
    for (raw, code) in [
        ("[{\"a\":".to_owned(), "invalid_json"),
        (
            r#"[{"a":{"id":1,"\u0069d":2}}]"#.to_owned(),
            "duplicate_key",
        ),
        (r#"[{"a":1.25,"a":2}]"#.to_owned(), "duplicate_key"),
        ("[] []".to_owned(), "invalid_json"),
        ("{}".to_owned(), "expected_array"),
        ("[".repeat(13) + &"]".repeat(13), "too_deep"),
        (" ".repeat(1 << 20) + "[]", "input_too_large"),
        (json!(vec![0; 257]).to_string(), "too_many_items"),
        (
            (0..257)
                .map(|i| (i.to_string(), Value::Null))
                .collect::<Value>()
                .to_string(),
            "too_many_items",
        ),
    ] {
        assert_eq!(check("inspect", raw.as_bytes(), 1)[0]["code"], code);
    }
}

#[test]
fn rejects_symlinks_and_non_regular_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let path = root.join("input");
    fs::write(&path, PARTIAL).unwrap();
    symlink(&path, root.join("link")).unwrap();
    symlink(&root, root.join("alias")).unwrap();
    for name in ["link", "alias/input", ".", "absent"] {
        let output = cli()
            .args(["inspect", "--json"])
            .arg(root.join(name))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["results"][0]["code"], "input_error");
    }
    assert_eq!(fs::read_to_string(path).unwrap(), PARTIAL);
}

#[test]
fn bounded_output_and_opaque_content() {
    let mut item: Value = serde_json::from_str(PARTIAL).unwrap();
    item[0]["text"] = json!("opaque-content");
    item[0]["sources"] = json!([{
        "reference":"https://example.invalid/opaque-content",
        "content_id":format!("sha256:{}", "a".repeat(64))
    }]);
    let batch = json!(vec![&item[0]; 256]);
    let rows = check("inspect", batch.to_string().as_bytes(), 0);
    assert_eq!(rows.as_array().unwrap().len(), 256 * 3);
    assert!(!rows.to_string().contains("opaque-content"));
    let invalid = br#"[{"opaque-content": "opaque-content"}]"#;
    assert!(
        !check("inspect", invalid, 1)
            .to_string()
            .contains("opaque-content")
    );
    let at_limit = " ".repeat((1 << 20) - 2) + "[]";
    assert_eq!(check("inspect", at_limit.as_bytes(), 0), json!([]));
}

#[test]
fn usage_is_distinct_from_invalid_input() {
    let help = cli().arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(help.stdout.starts_with(b"Usage:"));
    for args in [["repair", "--json", "-"], ["inspect", "--json", "--write"]] {
        let output = cli().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["results"][0]["code"], "usage");
    }
}
