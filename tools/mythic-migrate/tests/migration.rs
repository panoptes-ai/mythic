// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
    process::{Command, Stdio},
    sync::Barrier,
    thread,
};
use tempfile::{TempDir, tempdir};

const FIXTURE: &str = include_str!("../fixtures/fixture-a.json");
const V0: &str = include_str!("../../../fixtures/mythic-format/v0/valid/all-kinds.json");
const FUTURE: &str = include_str!("../../../fixtures/mythic-format/v0/invalid/future-version.json");

fn cli(dir: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mythic-migrate"));
    cmd.current_dir(dir).env_clear();
    if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE") {
        cmd.env("LLVM_PROFILE_FILE", profile);
    }
    cmd
}

fn run(dir: &Path, args: &[&str], code: i32) -> String {
    let out = cli(dir).args(args).output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stderr.is_empty());
    assert!(out.stdout.len() <= 512 * 1024);
    String::from_utf8(out.stdout).unwrap().trim_end().to_owned()
}

fn preview(dir: &Path) -> Value {
    serde_json::from_str(&run(dir, &["dry-run", "--fixture", "input"], 0)).unwrap()
}

fn apply(id: &str) -> [&str; 6] {
    ["apply", "--fixture", "input", "bundle", "--plan", id]
}

fn restore(id: &str) -> [&str; 6] {
    ["restore", "--fixture", "bundle", "restored", "--plan", id]
}

fn prepare(input: &str) -> (TempDir, String) {
    let dir = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    fs::write(dir.path().join("input"), input).unwrap();
    let id = preview(dir.path())["plan"].as_str().unwrap().to_owned();
    (dir, id)
}

fn published(input: &str) -> (TempDir, String) {
    let (dir, id) = prepare(input);
    run(dir.path(), &apply(&id), 0);
    (dir, id)
}

#[test]
fn production_registry_is_empty_and_fixture_mode_is_explicit() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let report = run(root, &["transitions"], 0);
    assert!(report.contains("Production transitions: 0"));
    assert!(report.contains("Fixture only (--fixture): fixture-a -> v0"));
    assert!(report.contains("restore --fixture"));
    let help = run(root, &["--help"], 0);
    for args in [
        vec!["dry-run", "input"],
        vec!["apply", "--fixture", "input", "bundle"],
        vec!["restore", "bundle", "target"],
    ] {
        assert_eq!(run(root, &args, 2), help);
    }
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
}

#[test]
fn preview_binds_both_byte_streams_without_printing_content_or_writing() {
    let (dir, id) = prepare(FIXTURE);
    let root = dir.path();
    let report = preview(root);
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(root.join("input")).unwrap(), FIXTURE);
    assert!(!report.to_string().contains("café"));
    let manifest = &report["manifest"];
    assert_eq!(manifest["record_count"], 6);
    assert_eq!(
        manifest["changes_per_record"],
        json!({
            "schema_version":{"from":"fixture-a","to":0},
            "rename":{"from":"statement","to":"text"}
        })
    );
    run(root, &apply(&id), 0);
    for (file, expected) in [
        ("manifest.json", json!(id)),
        ("original.json", manifest["original.json"].clone()),
        ("records.json", manifest["records.json"].clone()),
    ] {
        let path = root.join("bundle").join(file);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            expected,
            format!("sha256:{:x}", Sha256::digest(fs::read(path).unwrap()))
        );
    }
}

#[test]
fn all_kinds_equal_the_accepted_batch_and_restore_exact_bytes_without_input() {
    let (dir, id) = published(FIXTURE);
    let root = dir.path();
    let accepted: Value = serde_json::from_str(V0).unwrap();
    let records: Value =
        serde_json::from_slice(&fs::read(root.join("bundle/records.json")).unwrap()).unwrap();
    assert_eq!(records, accepted["records"]);
    assert_eq!(fs::read_to_string(root.join("input")).unwrap(), FIXTURE);
    fs::remove_file(root.join("input")).unwrap();
    run(root, &["verify", "--fixture", "bundle", "--plan", &id], 0);
    run(root, &restore(&id), 0);
    assert_eq!(fs::read_to_string(root.join("restored")).unwrap(), FIXTURE);
}

#[test]
fn partial_history_preserves_unknown_targets_and_inert_source_attribution() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let mut relationship = fixture[5].clone();
    relationship["object"]["revision"] = json!(99);
    relationship["sources"] = json!([{
        "reference":"git:abc123/private-source",
        "content_id": format!("sha256:{}", "a".repeat(64))
    }]);
    relationship["statement"] = json!("touch unexpected");
    let mut history = json!([relationship, fixture[4], fixture[0]]);
    let (dir, _) = published(&history.to_string());
    let root = dir.path();
    assert!(!root.join("unexpected").exists());
    let report = preview(root).to_string();
    assert!(!report.contains("private-source") && !report.contains("unexpected"));
    for item in history.as_array_mut().unwrap() {
        item["schema_version"] = json!(0);
        item["text"] = item.as_object_mut().unwrap().remove("statement").unwrap();
    }
    let records: Value =
        serde_json::from_slice(&fs::read(root.join("bundle/records.json")).unwrap()).unwrap();
    assert_eq!(records, history);
}

#[test]
fn equivalent_replays_keep_order_but_divergence_is_a_conflict() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let first = &fixture[0];
    let replay = first
        .to_string()
        .replace("\"revision\":1", "\"revision\":0.10e1");
    let (dir, id) = published(&format!("[{first},{replay}]"));
    let root = dir.path();
    let records: Value =
        serde_json::from_slice(&fs::read(root.join("bundle/records.json")).unwrap()).unwrap();
    assert_eq!(records.as_array().unwrap().len(), 2);
    assert_eq!(records[0], records[1]);
    for (changed, code) in [
        (replay.replace("café", "tea"), "revision_conflict"),
        (
            replay.replace("\"decision\"", "\"intent\""),
            "identity_kind_conflict",
        ),
    ] {
        for pair in [format!("{first},{changed}"), format!("{changed},{first}")] {
            fs::write(root.join("input"), format!("[{pair}]")).unwrap();
            assert_eq!(run(root, &apply(&id), 1), code);
        }
    }
}

#[test]
fn nested_duplicate_is_identified_before_schema_validation() {
    let dir = tempdir().unwrap();
    let repeated = FIXTURE.replace("\"subject\": {", r#""subject": {"\u0069d":0,"#);
    fs::write(dir.path().join("input"), repeated).unwrap();
    assert_eq!(run(dir.path(), &apply("unused"), 1), "duplicate_key");
}

#[test]
fn full_batch_at_the_byte_limit_is_recoverable() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let batch = json!(vec![&fixture[0]; 256]).to_string();
    let input = " ".repeat((1 << 20) - batch.len()) + &batch;
    let (dir, id) = published(&input);
    run(dir.path(), &restore(&id), 0);
    assert_eq!(
        fs::read_to_string(dir.path().join("restored")).unwrap(),
        input
    );
}

#[test]
fn refusals_leave_only_the_untouched_input() {
    let future: Value = serde_json::from_str(FUTURE).unwrap();
    let dir = tempdir().unwrap();
    let root = dir.path();
    for invalid in [
        future["records"].to_string(),
        FIXTURE.replacen("\"fixture-a\"", "0", 1),
        FIXTURE.replace("\"statement\":", "\"text\":null,\"statement\":"),
        FIXTURE.replace("statement", "secret-name"),
        FIXTURE.replace("\"revision\": 1", "\"revision\": 1.000000000000000001"),
        FIXTURE.replace("\"revision\": 1", "\"revision\": 1e999999999999"),
        FIXTURE.replace("\"revision\": 1", "\"revision\": 0"),
        FIXTURE.replace("\"sources\": []", "\"sources\": [], \"secret-name\": true"),
        FIXTURE.replace("\"subject\": {", r#""subject": {"extra":true,"#),
        "{}".into(),
        "[]".into(),
        "[0]".into(),
        "[{}]".into(),
        "[] []".into(),
        "[".repeat(13) + &"]".repeat(13),
        " ".repeat(1 << 20) + "[]",
        json!(vec![1; 257]).to_string(),
        (0..257)
            .map(|n| (n.to_string(), Value::Null))
            .collect::<Value>()
            .to_string(),
    ] {
        fs::write(root.join("input"), &invalid).unwrap();
        let error = run(root, &["dry-run", "--fixture", "input"], 1);
        assert!(!error.contains("secret-name"));
        assert_eq!(run(root, &apply("unreviewed"), 1), error);
        assert_eq!(fs::read_to_string(root.join("input")).unwrap(), invalid);
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    }
}

#[test]
fn even_whitespace_changes_invalidate_review() {
    let (dir, id) = prepare(FIXTURE);
    fs::write(dir.path().join("input"), format!("{FIXTURE} ")).unwrap();
    assert_eq!(run(dir.path(), &apply(&id), 1), "plan_mismatch");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn recovery_refuses_corruption_unexpected_files_and_a_different_review() {
    let (dir, id) = published(FIXTURE);
    let root = dir.path();
    assert_eq!(run(root, &restore("wrong"), 1), "plan_mismatch");
    for name in ["original.json", "records.json", "manifest.json"] {
        let file = root.join("bundle").join(name);
        let original = fs::read(&file).unwrap();
        fs::write(&file, b"[]").unwrap();
        run(root, &restore(&id), 1);
        assert_eq!(fs::read(&file).unwrap(), b"[]");
        fs::write(file, original).unwrap();
    }
    fs::write(root.join("bundle/extra"), "").unwrap();
    assert_eq!(run(root, &restore(&id), 1), "unexpected_bundle_entry");
    assert!(!root.join("restored").exists());
}

#[test]
fn links_and_traversal_cannot_select_input_bundle_or_target() {
    let (dir, id) = published(FIXTURE);
    let root = dir.path();
    symlink("input", root.join("link")).unwrap();
    symlink("bundle", root.join("alias")).unwrap();
    fs::hard_link(root.join("input"), root.join("hard")).unwrap();
    for name in [
        "link",
        "hard",
        "alias/original.json",
        "bundle/../input",
        ".",
        "-",
    ] {
        run(root, &["dry-run", "--fixture", name], 2);
    }
    for name in ["alias", "bundle/.", ".mythic-stage-bundle", "../bundle"] {
        run(root, &["verify", "--fixture", name, "--plan", &id], 2);
    }
    for target in [
        "link",
        "input",
        "../escape",
        "alias/file",
        "-bad",
        ".pending",
    ] {
        run(
            root,
            &["restore", "--fixture", "bundle", target, "--plan", &id],
            2,
        );
    }
    fs::remove_file(root.join("bundle/records.json")).unwrap();
    symlink("original.json", root.join("bundle/records.json")).unwrap();
    run(root, &restore(&id), 2);
    assert!(!root.join("restored").exists());
    assert_eq!(fs::read_to_string(root.join("input")).unwrap(), FIXTURE);
}

#[test]
fn competing_publishers_have_one_winner_and_cannot_overwrite() {
    let (dir, id) = prepare(FIXTURE);
    let root = dir.path();
    for args in [apply(&id), restore(&id)] {
        let barrier = Barrier::new(2);
        let run_once = || {
            barrier.wait();
            cli(root)
                .args(args)
                .output()
                .unwrap()
                .status
                .code()
                .unwrap()
        };
        let mut exits = thread::scope(|scope| {
            let other = scope.spawn(run_once);
            [run_once(), other.join().unwrap()]
        });
        exits.sort();
        assert_eq!(exits, [0, 2]);
        assert_eq!(run(root, &args, 2), "destination_exists");
    }
    assert_eq!(fs::read_to_string(root.join("restored")).unwrap(), FIXTURE);
}

#[test]
fn incomplete_staging_cannot_be_resumed_or_mistaken_for_a_bundle() {
    let (dir, id) = prepare(FIXTURE);
    let root = dir.path();
    let stage = root.join(".mythic-stage-bundle");
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join(".pending"), "partial").unwrap();
    assert_eq!(run(root, &apply(&id), 2), "stage_unavailable");
    run(root, &restore(&id), 2);
    assert!(!root.join("bundle").exists());
    assert_eq!(
        fs::read_to_string(stage.join(".pending")).unwrap(),
        "partial"
    );
}

#[test]
fn lost_acknowledgement_after_publish_is_recoverable() {
    let (dir, id) = prepare(FIXTURE);
    let root = dir.path();
    // A closed reader forces a broken pipe on the final acknowledgement.
    let (reader, writer) = io::pipe().unwrap();
    drop(reader);
    let status = cli(root)
        .args(apply(&id))
        .stdout(Stdio::from(writer))
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
    run(root, &["verify", "--fixture", "bundle", "--plan", &id], 0);
    run(root, &restore(&id), 0);
    assert_eq!(fs::read_to_string(root.join("restored")).unwrap(), FIXTURE);
}
