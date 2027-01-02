// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use anyhow::Result;
use mythic_factory::{
    git::{Repo, execute},
    github,
    model::*,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    sync::{Arc, Barrier},
    thread,
};

fn fixtures() -> (Policy, Features) {
    parse_policy(
        include_str!("../../../docs/factory/policy.json"),
        include_str!("../../../docs/alpha/roadmap.json"),
    )
    .unwrap()
}
fn claim(state: &mut State, id: &str, workspace: &str) -> Claim {
    let (p, fs) = fixtures();
    let c = Claim {
        feature: id.into(),
        issue: 0,
        scope: p.features[id].scope.clone(),
        workspace: workspace.into(),
        actor: "alice".into(),
        token: String::new(),
        branch: format!("work/{workspace}"),
        base: "base".into(),
        policy: "policy".into(),
        packet: String::new(),
        updated: 0,
        phase: "implementing".into(),
        added_scopes: vec![],
    };
    state.reserve(&fs[id], &p.features[id], c, 100).unwrap()
}
fn owner(c: &Claim) -> Owner {
    Owner {
        workspace: c.workspace.clone(),
        actor: c.actor.clone(),
        token: c.token.clone(),
    }
}
fn evidence(id: &str) -> Value {
    let (_, fs) = fixtures();
    let f = &fs[id];
    let count = ["happy", "edge", "cross"]
        .iter()
        .map(|k| f[k].as_array().unwrap().len())
        .sum::<usize>();
    let criteria: BTreeMap<_,_> = (1..=count).map(|n| (format!("AC-{n:02}"),json!({"result":"pass","procedure":"executed procedure","evidence":"immutable log"}))).collect();
    let successors: BTreeMap<_,_> = f["handoff"]["direct_successors"].as_array().unwrap().iter().map(|s| (s.as_str().unwrap(),json!({"artifact_url":"artifact","revision":"sha","handoff_url":"handoff","remaining_blockers":["other prerequisite"]}))).collect();
    json!({"version":1,"feature":id,"head":"head","target":"target","criteria":criteria,"review":{"accepted_by":"maintainer","url":"acceptance"},"decisions":[],"successors":successors})
}
fn slot(c: &Claim) -> Integration {
    Integration {
        feature: c.feature.clone(),
        token: c.token.clone(),
        head: "head".into(),
        target: "target".into(),
        evidence: evidence(&c.feature),
        checks: vec![],
    }
}
fn change<'a>(operation: &'a str, o: &'a Owner) -> Change<'a> {
    Change {
        operation,
        feature: "UX-01",
        owner: o,
        now: 110,
        note: "inspected",
        stale: 1800,
        previous: "",
        branch: "work/one",
        scope: None,
    }
}

#[test]
fn three_foundations_coexist() {
    let mut s = State::default();
    for id in ["UX-01", "DSK-01", "FMT-01"] {
        claim(&mut s, id, id);
    }
    assert_eq!(s.claims.len(), 3);
    s.validate().unwrap();
}
#[test]
fn provisional_decision_and_solo_reference_are_independently_ready() -> Result<()> {
    let (policy, features) = fixtures();
    let rows = project_rows(&policy);
    let updates = mythic_factory::project::plan(&policy, &features, &State::default(), &rows)?;
    for (id, issue, status) in [
        ("UX-05", 112, "Ready"),
        ("UX-02", 19, "Ready"),
        ("UX-03", 20, "Ready"),
        ("UX-06", 113, "Ready"),
        ("UX-07", 114, "Backlog"),
        ("UX-08", 118, "Ready"),
    ] {
        assert_eq!(policy.features[id].issue, issue);
        assert!(
            updates.iter().any(|u| u.issue == issue && u.to == status),
            "{id}"
        );
    }
    let release = policy.backlog_issues["REL-03"];
    assert!(
        updates
            .iter()
            .any(|u| u.issue == release && u.to == "Backlog")
    );
    claim_together(&[("UX-08", 118), ("UX-03", 20)])
}

#[test]
fn history_and_release_require_the_maintainer_reference() {
    let (_, features) = fixtures();
    let successors = |id: &str| &features[id]["handoff"]["direct_successors"];
    assert_eq!(successors("UX-05"), &json!(["UX-02"]));
    assert_eq!(successors("UX-08"), &json!(["REL-03", "UX-07"]));
    assert_eq!(features["UX-03"]["deps"], json!(["UX-02", "UX-06"]));
    for consumer in ["UX-07", "REL-03"] {
        assert!(
            features[consumer]["deps"]
                .as_array()
                .unwrap()
                .iter()
                .any(|id| id == "UX-08"),
            "{consumer} requires the maintainer reference"
        );
    }
}

#[test]
fn studies_share_accepted_inputs_but_exclude_their_writers() {
    let (policy, _) = fixtures();
    let scope = |id: &str| &policy.features[id].scope;
    assert_eq!(
        scope("UX-03").paths,
        ["docs/research/interaction-decision/README.md"]
    );
    for (reader, writer) in [
        ("UX-05", "UX-01"),
        ("UX-02", "UX-01"),
        ("UX-02", "UX-05"),
        ("UX-03", "UX-02"),
        ("UX-03", "UX-06"),
        ("UX-07", "UX-01"),
        ("UX-07", "UX-08"),
        ("UX-08", "UX-01"),
        ("UX-06", "UX-01"),
        ("UX-06", "UX-02"),
        ("UX-06", "RUN-06"),
    ] {
        assert!(
            scope(reader).conflicts(scope(writer)),
            "{reader} and {writer}"
        );
    }
    assert!(!scope("UX-02").conflicts(scope("UX-07")));
    assert!(!scope("UX-02").conflicts(scope("UX-08")));
    assert!(!scope("UX-05").conflicts(scope("UX-08")));
}

#[test]
fn execution_consumers_can_coexist_but_exclude_prerequisite_writers() {
    let (policy, _) = fixtures();
    let scope = |id: &str| &policy.features[id].scope;
    let consumers = ["FMT-03", "SEC-01", "CDX-01", "CLD-01"];
    for (i, id) in consumers.iter().enumerate() {
        assert!(scope(id).conflicts(scope("FMT-02")), "{id}");
        for other in &consumers[..i] {
            assert!(!scope(id).conflicts(scope(other)), "{id} and {other}");
        }
    }
    assert!(scope("FMT-03").conflicts(scope("FMT-01")));
}
#[test]
fn security_implementations_can_be_claimed_together() -> Result<()> {
    let (policy, features) = fixtures();
    let rows = project_rows(&policy);
    let mut state = State::default();
    for (id, issue) in [("SEC-02", 31), ("SEC-03", 32), ("SEC-04", 62)] {
        let plan = mythic_factory::project::plan(&policy, &features, &state, &rows)?;
        assert!(
            plan.iter().any(|u| u.issue == issue && u.to == "Ready"),
            "{id}"
        );
        claim(&mut state, id, id);
    }
    state.validate()
}

#[test]
fn security_scopes_exclude_writers_of_their_inputs() {
    let (policy, _) = fixtures();
    for id in ["SEC-02", "SEC-03", "SEC-04"] {
        let scope = &policy.features[id].scope;
        for writer in ["SEC-01", "FMT-02"] {
            assert!(
                scope.conflicts(&policy.features[writer].scope),
                "{id} and {writer}"
            );
        }
        for path in ["Cargo.toml", "Cargo.lock", "crates/mythic-core/src/lib.rs"] {
            assert!(!permits(path, &scope.paths), "{id} and {path}");
        }
    }
    for (id, writer) in [
        ("SEC-02", "DSK-01"),
        ("SEC-03", "FMT-01"),
        ("SEC-03", "FMT-03"),
        ("SEC-04", "DSK-01"),
        ("SEC-04", "CDX-01"),
    ] {
        assert!(
            policy.features[id]
                .scope
                .conflicts(&policy.features[writer].scope),
            "{id} and {writer}"
        );
    }
}

#[test]
fn runtime_decisions_and_context_stay_ready_during_parallel_pickup() -> Result<()> {
    let (policy, features) = fixtures();
    let rows = project_rows(&policy);
    let mut state = State::default();
    for (id, issue) in [("RUN-01", 33), ("MAP-04", 56), ("SEC-06", 64)] {
        let plan = mythic_factory::project::plan(&policy, &features, &state, &rows)?;
        assert!(
            plan.iter().any(|u| u.issue == issue && u.to == "Ready"),
            "{id}"
        );
        claim(&mut state, id, id);
    }
    state.validate()
}

#[test]
fn scheduling_and_migration_can_be_claimed_together() -> Result<()> {
    let (policy, features) = fixtures();
    let rows = project_rows(&policy);
    let mut state = State::default();
    for (id, issue, directory, writers) in [
        (
            "RUN-06",
            68,
            "crates/mythic-scheduler/",
            &["RUN-01", "SEC-01", "SEC-02", "SEC-03", "FMT-02"][..],
        ),
        (
            "FMT-04",
            69,
            "tools/mythic-migrate/",
            &["FMT-01", "FMT-02", "FMT-03"],
        ),
    ] {
        let prepared = &policy.features[id];
        assert_eq!(prepared.issue, issue);
        assert_eq!(prepared.scope.paths, [directory]);
        for writer in writers {
            assert!(
                prepared.scope.conflicts(&policy.features[*writer].scope),
                "{id} must exclude {writer}"
            );
        }
        let plan = mythic_factory::project::plan(&policy, &features, &state, &rows)?;
        assert!(
            plan.iter().any(|u| u.issue == issue && u.to == "Ready"),
            "{id}"
        );
        claim(&mut state, id, id);
    }
    state.validate()
}

#[test]
fn repository_storage_excludes_writers_of_all_format_inputs() {
    let (policy, _) = fixtures();
    let scope = &policy.features["GIT-01"].scope;
    for writer in ["FMT-01", "FMT-02", "FMT-03", "FMT-04"] {
        assert!(scope.conflicts(&policy.features[writer].scope), "{writer}");
    }
}

#[test]
fn repository_storage_can_start_during_human_evaluation() -> Result<()> {
    let (policy, features) = fixtures();
    assert_eq!(policy.features["GIT-01"].issue, 27);
    let mut state = State::default();
    claim(&mut state, "UX-05", "study");
    let rows = project_rows(&policy);
    let updates = mythic_factory::project::plan(&policy, &features, &state, &rows)?;
    assert!(updates.iter().any(|u| u.issue == 27 && u.to == "Ready"));
    claim(&mut state, "GIT-01", "store");
    state.validate()
}

#[test]
fn repository_readers_can_join_the_walkthrough_but_exclude_input_writers() -> Result<()> {
    let (policy, features) = fixtures();
    let rows = project_rows(&policy);
    let mut state = State::default();
    claim(&mut state, "UX-06", "study");
    for (id, issue) in [("GIT-02", 28), ("GIT-03", 29)] {
        let reader = &policy.features[id];
        assert_eq!(reader.issue, issue);
        for writer in ["GIT-01", "FMT-01", "FMT-03"] {
            assert!(
                reader.scope.conflicts(&policy.features[writer].scope),
                "{id} and {writer}"
            );
        }
        let plan = mythic_factory::project::plan(&policy, &features, &state, &rows)?;
        assert!(
            plan.iter().any(|u| u.issue == issue && u.to == "Ready"),
            "{id}"
        );
        claim(&mut state, id, id);
    }
    state.validate()
}

#[test]
fn workspace_and_inventory_can_be_claimed_together() -> Result<()> {
    claim_together(&[("RUN-02", 34), ("MAP-01", 41)])
}

#[test]
fn cancellation_recovery_and_relationships_can_be_claimed_together() -> Result<()> {
    claim_together(&[("RUN-03", 35), ("RUN-05", 67), ("MAP-05", 57)])
}

#[test]
fn revocation_can_share_workspace_and_audit_inputs_with_recovery() -> Result<()> {
    claim_together(&[("RUN-05", 67), ("SEC-05", 63)])
}

#[test]
fn event_stream_and_solo_reference_can_share_the_protocol() -> Result<()> {
    claim_together(&[("RUN-04", 36), ("UX-08", 118)])
}

#[test]
fn desktop_inspection_can_share_the_protocol_with_the_solo_reference() -> Result<()> {
    claim_together(&[("DSK-02", 22), ("UX-08", 118)])
}

#[test]
fn desktop_inspection_excludes_unapproved_paths_and_conflicting_workers() {
    let (policy, _) = fixtures();
    let scope = &policy.features["DSK-02"].scope;
    for path in [
        "Cargo.toml",
        "rust-toolchain.toml",
        "crates/mythic-core/Cargo.toml",
        "crates/mythic-revocation/src/lib.rs",
        ".github/workflows/desktop.yml",
        "docs/alpha/roadmap.json",
    ] {
        assert!(!permits(path, &scope.paths), "{path}");
    }
    for id in [
        "DSK-01", "SEC-02", "SEC-05", "UX-01", "UX-02", "UX-03", "UX-06",
    ] {
        assert!(scope.conflicts(&policy.features[id].scope), "{id}");
    }
}

#[test]
fn desktop_input_cannot_change_recordings_or_the_replay_model() {
    let (policy, _) = fixtures();
    let input = &policy.features["DSK-03"];
    assert_eq!(input.issue, 23);
    let paths = &input.scope.paths;
    assert!(permits("crates/mythic-desktop/src/host/field.rs", paths));
    for path in [
        "crates/mythic-desktop/src/host/recording/revocation.rs.txt",
        "crates/mythic-desktop/src/host/workload.rs",
        "crates/mythic-desktop/src/main.rs",
        "crates/mythic-core/src/inspection.rs",
        "Cargo.toml",
        "rust-toolchain.toml",
        "docs/alpha/roadmap.json",
    ] {
        assert!(!permits(path, paths), "{path}");
    }
}

#[test]
fn architecture_inspection_cannot_edit_its_evidence_or_the_cancellation_replay() {
    let (policy, _) = fixtures();
    let inspection = &policy.features["MAP-08"];
    assert_eq!(inspection.issue, 66);
    let paths = &inspection.scope.paths;
    for path in [
        "crates/mythic-core/src/architecture.rs",
        "crates/mythic-desktop/src/host/architecture/inspector.rs",
    ] {
        assert!(permits(path, paths), "{path}");
    }
    for path in [
        "crates/mythic-relationships/fixtures/records.json",
        "crates/mythic-analysis/src/lib.rs",
        "crates/mythic-core/src/inspection.rs",
        "crates/mythic-core/src/replay.rs",
        "crates/mythic-desktop/src/host/recording/revocation.rs.txt",
        "crates/mythic-desktop/src/host/workload.rs",
        "crates/mythic-desktop/src/host/architecture_other.rs",
        "docs/alpha/roadmap.json",
        "Cargo.toml",
        "rust-toolchain.toml",
    ] {
        assert!(!permits(path, paths), "{path}");
    }
}

#[test]
fn decision_links_can_extend_dispatch_without_rewriting_its_sources() {
    let (policy, _) = fixtures();
    let links = &policy.features["MAP-02"];
    assert_eq!(links.issue, 42);
    let paths = &links.scope.paths;
    for path in [
        "crates/mythic-core/src/architecture/links.rs",
        "crates/mythic-core/tests/fixtures/decision-links.json",
        "crates/mythic-desktop/src/host/architecture/inspector.rs",
    ] {
        assert!(permits(path, paths), "{path}");
    }
    for path in [
        "crates/mythic-decisions/tests/history.json",
        "crates/mythic-relationships/fixtures/records.json",
        "crates/mythic-audit/src/lib.rs",
        "crates/mythic-core/tests/fixtures/other.json",
        "crates/mythic-core/src/replay.rs",
        "crates/mythic-desktop/src/host.rs",
        "crates/mythic-desktop/src/host/architecture_other.rs",
        "tools/mythic-inspect/src/main.rs",
        "docs/alpha/roadmap.json",
    ] {
        assert!(!permits(path, paths), "{path}");
    }
}

#[test]
fn freshness_can_consume_events_without_changing_the_stream_or_its_evidence() {
    let (policy, _) = fixtures();
    let freshness = &policy.features["MAP-03"];
    assert_eq!(freshness.issue, 43);
    let paths = &freshness.scope.paths;
    for path in [
        "crates/mythic-core/src/architecture/freshness.rs",
        "crates/mythic-core/tests/freshness.rs",
        "crates/mythic-desktop/src/host/architecture/links/compare.rs",
        "crates/mythic-events/tests/freshness.rs",
    ] {
        assert!(permits(path, paths), "{path}");
    }
    for path in [
        "crates/mythic-core/src/architecture/links.rs",
        "crates/mythic-core/tests/fixtures/decision-links.json",
        "crates/mythic-desktop/src/host/architecture/inspector.rs",
        "crates/mythic-events/src/journal.rs",
        "crates/mythic-events/tests/stream.rs",
        "crates/mythic-events/tests/support/mod.rs",
        "crates/mythic-events/Cargo.toml",
        "Cargo.lock",
        "docs/alpha/roadmap.json",
    ] {
        assert!(!permits(path, paths), "{path}");
    }
}

#[test]
fn ready_markers_cannot_override_unresolved_input_blockers() {
    let (policy, mut features) = fixtures();
    let mut rows = project_rows(&policy);
    rows.get_mut(&23).unwrap()["status"] = json!("Ready");
    let input = features.get_mut("DSK-03").unwrap();
    input["handoff"]["state"] = json!("ready");
    input["handoff"]["blockers"] = json!(["Design review pending"]);
    assert_eq!(
        readiness(input, &policy.features["DSK-03"], &rows),
        ["Handoff blocked"]
    );
}

#[test]
fn source_analysis_can_share_inspector_inputs_with_decisions() -> Result<()> {
    claim_together(&[("MAP-04", 56), ("MAP-07", 65)])
}

fn claim_together(workers: &[(&str, u64)]) -> Result<()> {
    let (policy, features) = fixtures();
    let rows = project_rows(&policy);
    let mut state = State::default();
    for &(id, issue) in workers {
        assert_eq!(policy.features[id].issue, issue);
        let updates = mythic_factory::project::plan(&policy, &features, &state, &rows)?;
        assert!(
            updates.iter().any(|u| u.issue == issue && u.to == "Ready"),
            "{id}"
        );
        claim(&mut state, id, id);
    }
    state.validate()
}

#[test]
fn headless_workers_only_own_their_library() {
    let (policy, _) = fixtures();
    for (id, directory) in [
        ("RUN-01", "crates/mythic-runtime/"),
        ("RUN-02", "crates/mythic-workspace/"),
        ("RUN-03", "crates/mythic-cancellation/"),
        ("RUN-04", "crates/mythic-events/"),
        ("RUN-05", "crates/mythic-recovery/"),
        ("MAP-01", "crates/mythic-inventory/"),
        ("MAP-04", "crates/mythic-decisions/"),
        ("MAP-05", "crates/mythic-relationships/"),
        ("MAP-07", "crates/mythic-analysis/"),
        ("SEC-05", "crates/mythic-revocation/"),
        ("SEC-06", "crates/mythic-context/"),
        ("GIT-01", "crates/mythic-store/"),
        ("GIT-02", "crates/mythic-watch/"),
        ("GIT-03", "crates/mythic-merge/"),
    ] {
        assert_eq!(policy.features[id].scope.paths, [directory], "{id}");
    }
}

#[test]
fn downstream_scopes_exclude_writers_of_direct_and_transitive_inputs() {
    let (policy, _) = fixtures();
    for (reader, input) in [
        ("DSK-03", "DSK-02"),
        ("RUN-03", "RUN-02"),
        ("RUN-04", "RUN-01"),
        ("RUN-04", "DSK-02"),
        ("RUN-04", "DSK-03"),
        ("RUN-04", "RUN-06"),
        ("RUN-05", "RUN-02"),
        ("MAP-02", "MAP-01"),
        ("MAP-02", "SEC-03"),
        ("MAP-02", "MAP-04"),
        ("MAP-02", "MAP-05"),
        ("MAP-02", "MAP-07"),
        ("MAP-02", "MAP-08"),
        ("MAP-03", "MAP-02"),
        ("MAP-03", "RUN-04"),
        ("MAP-05", "MAP-01"),
        ("MAP-07", "MAP-01"),
        ("MAP-07", "MAP-05"),
        ("MAP-07", "SEC-06"),
        ("MAP-08", "DSK-03"),
        ("MAP-08", "UX-03"),
        ("MAP-08", "MAP-05"),
        ("MAP-08", "MAP-07"),
        ("SEC-05", "SEC-02"),
        ("SEC-05", "SEC-03"),
        ("SEC-05", "RUN-03"),
    ] {
        let scope = &policy.features[reader].scope;
        let prerequisite = &policy.features[input].scope;
        assert!(scope.conflicts(prerequisite), "{reader} and {input}");
        for read in &prerequisite.reads {
            assert!(scope.reads.contains(read), "{reader} needs {read}");
        }
    }
}

#[test]
fn inventory_excludes_writers_of_observation_and_inspection_inputs() {
    let (policy, _) = fixtures();
    let scope = &policy.features["MAP-01"].scope;
    for writer in ["GIT-02", "GIT-01", "FMT-03", "FMT-01", "FMT-02"] {
        assert!(scope.conflicts(&policy.features[writer].scope), "{writer}");
    }
}

#[test]
fn headless_workers_exclude_writers_of_contracts_and_test_inputs() {
    let (policy, _) = fixtures();
    for (id, writers) in [
        ("RUN-01", &["SEC-02", "SEC-03"][..]),
        (
            "RUN-02",
            &["RUN-01", "GIT-03", "GIT-01", "SEC-02", "SEC-03", "FMT-01"],
        ),
        ("MAP-04", &["FMT-01", "FMT-03", "SEC-03"]),
        ("SEC-06", &["SEC-04"]),
    ] {
        let scope = &policy.features[id].scope;
        for writer in ["FMT-02", "SEC-01"].iter().chain(writers) {
            assert!(
                scope.conflicts(&policy.features[*writer].scope),
                "{id} and {writer}"
            );
        }
    }
}

#[test]
fn duplicate_feature_workspace_branch_denied() {
    let (p, fs) = fixtures();
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    assert!(
        s.reserve(&fs["UX-01"], &p.features["UX-01"], c.clone(), 9999)
            .is_err()
    );
    assert!(
        s.reserve(&fs["FMT-01"], &p.features["FMT-01"], c.clone(), 110)
            .is_err()
    );
    let mut other = c;
    other.workspace = "two".into();
    assert!(
        s.reserve(&fs["FMT-01"], &p.features["FMT-01"], other, 110)
            .is_err()
    );
}
#[test]
fn read_write_and_path_conflicts_in_both_orders() {
    let a = Scope {
        writes: vec!["feature/a".into()],
        reads: vec!["contract".into()],
        paths: vec!["a/".into()],
    };
    let mut b = Scope {
        writes: vec!["feature/b".into()],
        reads: vec!["contract/schema".into()],
        paths: vec!["b/".into()],
    };
    assert!(!a.conflicts(&b));
    b.writes.push("contract/schema".into());
    assert!(a.conflicts(&b) && b.conflicts(&a));
    b.writes.pop();
    b.paths = vec!["a/file".into()];
    assert!(a.conflicts(&b) && b.conflicts(&a));
}
#[test]
fn paths_are_not_substrings_or_traversals() {
    assert!(!permits("foobar/a", &["foo/".into()]));
    assert!(permits("foo/a", &["foo/".into()]));
    assert!(!permits("Cargo.toml.bak", &["Cargo.toml".into()]));
    for path in ["../secret", "/root", "a/../b", "a//b", "a/*"] {
        assert!(
            Scope {
                writes: vec!["a".into()],
                reads: vec![],
                paths: vec![path.into()]
            }
            .validate()
            .is_err()
        );
    }
}
#[test]
fn stale_recovery_rotates_token_and_retains_work() {
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    let old = owner(&c);
    let new_owner = Owner {
        workspace: "two".into(),
        actor: "alice".into(),
        token: String::new(),
    };
    let mut r = change("recover", &new_owner);
    r.now = 9999;
    r.previous = &old.token;
    let recovered = s.change(&r).unwrap();
    assert_ne!(recovered.token, old.token);
    assert_eq!(recovered.branch, c.branch);
    assert_eq!(s.claims.len(), 1);
    assert!(s.change(&change("heartbeat", &old)).is_err());
}
#[test]
fn recovery_requires_stale_exact_token_note_and_branch() {
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    let o = owner(&c);
    let mut r = change("recover", &o);
    r.previous = &c.token;
    assert!(s.change(&r).is_err());
    r.now = 9999;
    r.previous = "wrong";
    assert!(s.change(&r).is_err());
    r.previous = &c.token;
    r.note = "";
    assert!(s.change(&r).is_err());
    r.note = "inspected";
    r.branch = "wrong";
    assert!(s.change(&r).is_err());
}
#[test]
fn wrong_actor_and_token_denied() {
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    let mut o = owner(&c);
    o.actor = "bob".into();
    assert!(s.owned("UX-01", &o).is_err());
    o.actor = "alice".into();
    o.token = "old".into();
    assert!(s.owned("UX-01", &o).is_err());
}
#[test]
fn release_requires_note_preserves_event() {
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    let o = owner(&c);
    let mut r = change("release", &o);
    r.note = "";
    assert!(s.change(&r).is_err());
    r.note = "WIP pushed";
    s.change(&r).unwrap();
    assert!(s.claims.is_empty());
    assert_eq!(s.events.last().unwrap()["operation"], "release");
}
#[test]
fn expansion_conflict_is_atomic() {
    let (p, _) = fixtures();
    let mut s = State::default();
    let a = claim(&mut s, "UX-01", "one");
    let b = claim(&mut s, "FMT-01", "two");
    let oa = owner(&a);
    let ob = owner(&b);
    let mut r = change("expand", &oa);
    r.scope = Some(("handoffs", &p.additional_scopes["handoffs"]));
    s.change(&r).unwrap();
    let before = serde_json::to_value(&s).unwrap();
    r.owner = &ob;
    r.feature = "FMT-01";
    assert!(s.change(&r).is_err());
    assert_eq!(before, serde_json::to_value(&s).unwrap());
}
#[test]
fn corrupt_or_unknown_ledger_denied() {
    let mut s = State {
        version: 2,
        ..State::default()
    };
    assert!(s.validate().is_err());
    s.version = 1;
    let c = claim(&mut s, "UX-01", "one");
    s.integration = Some(slot(&c));
    s.claims.clear();
    assert!(s.validate().is_err());
    assert!(
        serde_json::from_str::<State>(r#"{"version":1,"claims":{},"integration":[],"events":[]}"#)
            .is_err()
    );
}
#[test]
fn ready_requires_live_status_and_accepted_handoff() {
    let (p, fs) = fixtures();
    let mut f = fs["UX-01"].clone();
    let row = json!({"state":"OPEN","status":"Ready","archived":false,"labels":["type:feature"],"title":"UX-01: title"});
    let mut rows = BTreeMap::from([(18, row.clone())]);
    assert!(readiness(&f, &p.features["UX-01"], &rows).is_empty());
    for (key, value) in [
        ("status", json!("Backlog")),
        ("state", json!("CLOSED")),
        ("archived", json!(true)),
        ("labels", json!(["type:epic"])),
        ("title", json!("UX-02: wrong")),
    ] {
        let mut invalid = row.clone();
        invalid[key] = value;
        rows.insert(18, invalid);
        assert!(!readiness(&f, &p.features["UX-01"], &rows).is_empty());
    }
    rows.insert(18, row);
    f["deps"] = json!(["FMT-01"]);
    f["handoff"]["prerequisite_artifacts"] =
        json!([{"feature":"FMT-01","accepted":false,"revision":null,"artifact_url":null}]);
    assert!(!readiness(&f, &p.features["UX-01"], &rows).is_empty());
}
#[test]
fn evidence_requires_all_criteria_exact_revisions_and_successors() {
    let (_, fs) = fixtures();
    let valid = evidence("UX-01");
    validate_evidence(&valid, &fs["UX-01"], "head", "target").unwrap();
    for (key, value) in [
        ("head", json!("other")),
        ("target", json!("other")),
        ("criteria", json!({})),
        ("successors", json!({})),
        ("review", json!({})),
        ("decisions", Value::Null),
    ] {
        let mut bad = valid.clone();
        bad[key] = value;
        assert!(validate_evidence(&bad, &fs["UX-01"], "head", "target").is_err());
    }
    for result in ["fail", "not-run", "unknown"] {
        let mut bad = valid.clone();
        bad["criteria"]["AC-01"]["result"] = json!(result);
        assert!(validate_evidence(&bad, &fs["UX-01"], "head", "target").is_err());
    }
}
#[test]
fn successor_handoff_errors_identify_the_feature_and_field() {
    let (_, features) = fixtures();
    let mut packet = evidence("UX-01");
    for field in [
        "artifact_url",
        "revision",
        "handoff_url",
        "remaining_blockers",
    ] {
        let original = packet["successors"]["UX-02"][field].take();
        let error = validate_evidence(&packet, &features["UX-01"], "head", "target").unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("UX-02") && message.contains(field),
            "{message}"
        );
        packet["successors"]["UX-02"][field] = original;
    }
}

#[test]
fn feature_without_successors_requires_an_empty_handoff_map() {
    let (_, features) = fixtures();
    let mut packet = evidence("REL-04");
    validate_evidence(&packet, &features["REL-04"], "head", "target").unwrap();
    packet["successors"]["extra"] = json!({});
    assert!(validate_evidence(&packet, &features["REL-04"], "head", "target").is_err());
}

#[test]
fn missing_successor_handoffs_leave_integration_available_for_retry() {
    let (_, features) = fixtures();
    let mut state = State::default();
    let claim = claim(&mut state, "SEC-01", "one");
    let mut candidate = slot(&claim);
    candidate
        .evidence
        .as_object_mut()
        .unwrap()
        .remove("successors");

    let error = state
        .integrate(&features["SEC-01"], &owner(&claim), candidate, 110)
        .unwrap_err();
    assert!(error.to_string().contains("Missing successor handoffs"));
    assert!(state.integration.is_none());
    state
        .integrate(&features["SEC-01"], &owner(&claim), slot(&claim), 111)
        .unwrap();
}

#[test]
fn integration_exclusive_and_failure_retains_claims() {
    let (_, fs) = fixtures();
    let mut s = State::default();
    let a = claim(&mut s, "UX-01", "one");
    let b = claim(&mut s, "FMT-01", "two");
    let oa = owner(&a);
    let mut bad = slot(&a);
    bad.evidence["criteria"] = json!({});
    assert!(s.integrate(&fs["UX-01"], &oa, bad, 110).is_err());
    assert!(s.integration.is_none());
    assert_eq!(s.claims.len(), 2);
    s.integrate(&fs["UX-01"], &oa, slot(&a), 110).unwrap();
    assert!(
        s.integrate(&fs["FMT-01"], &owner(&b), slot(&b), 110)
            .is_err()
    );
    s.change(&change("unintegrate", &oa)).unwrap();
    assert!(s.integration.is_none());
    assert_eq!(s.claims.len(), 2);
}
#[test]
fn completion_requires_exact_merged_pr_and_handoffs() {
    let (_, fs) = fixtures();
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    let o = owner(&c);
    s.integrate(&fs["UX-01"], &o, slot(&c), 110).unwrap();
    let pr = json!({"state":"MERGED","isCrossRepository":false,"baseRefName":"main","headRefName":"work/one","headRefOid":"head","closingIssuesReferences":[{"url":"https://github.com/panoptes-ai/mythic/issues/18"}],"url":"https://github.com/panoptes-ai/mythic/pull/999"});
    for (key, value) in [
        ("state", json!("OPEN")),
        ("isCrossRepository", json!(true)),
        ("baseRefName", json!("other")),
        ("headRefOid", json!("different")),
        ("closingIssuesReferences", json!([])),
    ] {
        let mut bad = pr.clone();
        bad[key] = value;
        assert!(
            s.clone()
                .finish(&fs["UX-01"], &o, &evidence("UX-01"), &bad, "accepted", 120)
                .is_err()
        );
    }
    let mut bad = evidence("UX-01");
    bad["successors"] = json!({});
    assert!(
        s.clone()
            .finish(&fs["UX-01"], &o, &bad, &pr, "accepted", 120)
            .is_err()
    );
    s.finish(&fs["UX-01"], &o, &evidence("UX-01"), &pr, "accepted", 120)
        .unwrap();
    assert!(s.claims.is_empty() && s.integration.is_none());
}
#[test]
fn changed_packet_and_revoked_scope_denied() {
    let (p, mut fs) = fixtures();
    let mut s = State::default();
    let mut c = claim(&mut s, "UX-01", "one");
    current_reservation(&c, &p, &fs).unwrap();
    fs.get_mut("UX-01").unwrap()["handoff"]["decision_limits"] = json!("changed authority");
    assert!(current_reservation(&c, &p, &fs).is_err());
    let (_, fs) = fixtures();
    c.scope.paths.push("unreviewed/".into());
    assert!(current_reservation(&c, &p, &fs).is_err());
}
fn page(more: bool, cursor: Value) -> Value {
    json!({"data":{"organization":{"projectV2":{"items":{"nodes":[],"pageInfo":{"hasNextPage":more,"endCursor":cursor}}}}}})
}
#[test]
fn pagination_and_api_errors_fail_closed() {
    let mut calls = 0;
    github::project_pages(|cursor| {
        calls += 1;
        Ok(if cursor.is_none() {
            page(true, json!("next"))
        } else {
            page(false, Value::Null)
        })
    })
    .unwrap();
    assert_eq!(calls, 2);
    assert!(github::project_pages(|_| Ok(page(true, json!("same")))).is_err());
    assert!(github::project_pages(|_| Ok(json!({"errors":[{"message":"unavailable"}]}))).is_err());
    assert!(github::project_pages(|_| Ok(json!({"data":null}))).is_err());
}
#[test]
fn duplicate_and_truncated_project_data_denied() {
    let issue = json!({"isArchived":false,"fieldValueByName":{"name":"Ready"},"content":{"number":18,"title":"UX-01: title","state":"OPEN","repository":{"nameWithOwner":REPOSITORY},"labels":{"nodes":[{"name":"type:feature"}],"pageInfo":{"hasNextPage":false}}}});
    let mut p = page(false, Value::Null);
    p["data"]["organization"]["projectV2"]["items"]["nodes"] = json!([issue, issue]);
    assert!(github::project_pages(|_| Ok(p.clone())).is_err());
    let mut bad = issue;
    bad["content"]["labels"]["pageInfo"]["hasNextPage"] = json!(true);
    p["data"]["organization"]["projectV2"]["items"]["nodes"] = json!([bad]);
    assert!(github::project_pages(|_| Ok(p.clone())).is_err());
}
#[test]
fn trusted_check_rejects_legacy_reservation_missing_a_successor() {
    let (policy, features) = fixtures();
    let mut state = State::default();
    let claim = claim(&mut state, "UX-01", "one");
    let mut legacy = slot(&claim);
    legacy.evidence["successors"]
        .as_object_mut()
        .unwrap()
        .remove("UX-02");
    state.integration = Some(legacy);
    let pr = json!({"state":"OPEN","isCrossRepository":false,"baseRefName":"main",
        "headRefName":"work/one","headRefOid":"head","labels":[]});
    let paths = ["docs/research/alpha-evaluation/baseline.md".into()];

    let error = github::check(&state, &policy, &features, &pr, &paths, "target", 101).unwrap_err();
    assert!(error.to_string().contains("UX-02"));
}

#[test]
fn trusted_check_requires_exact_fresh_candidate_and_owned_paths() {
    let (p, fs) = fixtures();
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    s.integrate(&fs["UX-01"], &owner(&c), slot(&c), 100)
        .unwrap();
    let pr = json!({"state":"OPEN","isCrossRepository":false,"baseRefName":"main","headRefName":"work/one","headRefOid":"head","labels":[]});
    let paths = vec!["docs/research/alpha-evaluation/baseline.md".into()];
    github::check(&s, &p, &fs, &pr, &paths, "target", 101).unwrap();
    assert!(github::check(&s, &p, &fs, &pr, &paths, "new-target", 101).is_err());
    assert!(github::check(&s, &p, &fs, &pr, &paths, "target", 9999).is_err());
    assert!(
        github::check(
            &s,
            &p,
            &fs,
            &pr,
            &["src/unreserved.rs".into()],
            "target",
            101
        )
        .is_err()
    );
    assert!(github::check(&State::default(), &p, &fs, &pr, &paths, "target", 101).is_err());
    for key in ["headRefOid", "headRefName"] {
        let mut bad = pr.clone();
        bad[key] = json!("other");
        assert!(github::check(&s, &p, &fs, &bad, &paths, "target", 101).is_err());
    }
}
#[test]
fn maintenance_requires_label_allowlist_and_no_reserved_overlap() {
    let (p, fs) = fixtures();
    let mut s = State::default();
    let mut pr = json!({"state":"OPEN","isCrossRepository":false,"baseRefName":"main","headRefName":"maintenance","headRefOid":"head","labels":[]});
    let paths = vec!["docs/factory/README.md".into()];
    let readme = ["README.md".into()];
    assert!(github::check(&s, &p, &fs, &pr, &paths, "target", 101).is_err());
    assert!(github::check(&s, &p, &fs, &pr, &readme, "target", 101).is_err());
    pr["labels"] = json!([{"name":"factory:maintenance"}]);
    github::check(&s, &p, &fs, &pr, &paths, "target", 101).unwrap();
    github::check(&s, &p, &fs, &pr, &readme, "target", 101).unwrap();
    let mixed = ["README.md".into(), "README.md.bak".into()];
    assert!(github::check(&s, &p, &fs, &pr, &mixed, "target", 101).is_err());
    assert!(
        github::check(
            &s,
            &p,
            &fs,
            &pr,
            &["crates/mythic-core/lib.rs".into()],
            "target",
            101
        )
        .is_err()
    );
    let c = claim(&mut s, "UX-01", "one");
    let o = owner(&c);
    let mut r = change("expand", &o);
    r.scope = Some(("handoffs", &p.additional_scopes["handoffs"]));
    s.change(&r).unwrap();
    assert!(
        github::check(
            &s,
            &p,
            &fs,
            &pr,
            &["docs/alpha/roadmap.json".into()],
            "target",
            101
        )
        .is_err()
    );
}
#[test]
fn rust_skill_maintenance_requires_the_label_and_only_permits_the_installed_paths() -> Result<()> {
    let (policy, features) = fixtures();
    let state = State::default();
    let mut pr = json!({"state":"OPEN", "baseRefName":"main", "isCrossRepository":false,
        "headRefOid":"head", "labels":[]});
    let check = |pr: &Value, paths: &[String]| {
        github::check(&state, &policy, &features, pr, paths, "target", 101)
    };
    let paths = [
        ".agents/skills/rust-best-practices/SKILL.md",
        ".agents/skills/rust-best-practices/references/chapter_02.md",
        ".agents/skills/rust-best-practices.LICENSE",
        ".claude/skills/rust-best-practices",
        "skills-lock.json",
    ]
    .map(String::from);
    assert!(check(&pr, &paths).is_err());
    pr["labels"] = json!([{"name":"factory:maintenance"}]);
    check(&pr, &paths)?;
    for outside in [
        ".agents/skills/rust-best-practices-other/SKILL.md",
        ".agents/skills/rust-best-practices.LICENSE.bak",
        ".claude/skills/rust-best-practices/SKILL.md",
        ".claude/skills/other",
        "skills-lock.json.bak",
    ] {
        let mixed = [String::from("skills-lock.json"), String::from(outside)];
        assert!(
            check(&pr, &mixed).is_err(),
            "unexpectedly allowed {outside}"
        );
    }
    Ok(())
}

#[test]
fn verification_receipts_match_configured_commands() {
    let (p, _) = fixtures();
    let mut s = State::default();
    let c = claim(&mut s, "DSK-01", "one");
    let mut slot = slot(&c);
    assert!(check_receipts(&slot, &p.features["DSK-01"]).is_err());
    slot.checks = p.features["DSK-01"]
        .checks
        .iter()
        .map(|c| Check {
            command: c.clone(),
            result: "pass".into(),
            output_digest: "digest".into(),
        })
        .collect();
    check_receipts(&slot, &p.features["DSK-01"]).unwrap();
    slot.checks[0].result = "fail".into();
    assert!(check_receipts(&slot, &p.features["DSK-01"]).is_err());
}

struct Sandbox {
    _dir: tempfile::TempDir,
    remote: std::path::PathBuf,
    a: Repo,
    b: Repo,
}
impl Sandbox {
    fn new() -> Result<Self> {
        let dir = tempfile::tempdir()?;
        let remote = dir.path().join("remote.git");
        execute(
            dir.path(),
            "git",
            &["init", "--bare", remote.to_str().unwrap()],
            None,
        )?;
        let mut repos = Vec::new();
        for name in ["a", "b"] {
            let path = dir.path().join(name);
            execute(
                dir.path(),
                "git",
                &["clone", remote.to_str().unwrap(), path.to_str().unwrap()],
                None,
            )?;
            let repo = Repo {
                root: path,
                remote: "origin".into(),
            };
            repo.git(&["config", "user.email", "factory-test@example.invalid"])?;
            repo.git(&["config", "user.name", "Factory test"])?;
            repo.git(&["config", "core.hooksPath", "/dev/null"])?;
            repos.push(repo);
        }
        Ok(Self {
            _dir: dir,
            remote,
            a: repos.remove(0),
            b: repos.remove(0),
        })
    }
}

#[cfg(unix)]
#[test]
fn pre_push_checks_updates_once_and_propagates_failure() -> Result<()> {
    use std::{os::unix::fs::PermissionsExt, path::Path, process::Command};

    let env = Sandbox::new()?;
    let repo = &env.a;
    let hooks = Path::new(env!("CARGO_MANIFEST_DIR")).join("hooks");
    repo.git(&["config", "core.hooksPath", hooks.to_str().unwrap()])?;
    repo.git(&["commit", "--allow-empty", "-m", "first"])?;
    let bin = env._dir.path().join("bin");
    fs::create_dir(&bin)?;
    let cargo = bin.join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
test "$*" = 'run --manifest-path tools/factory/Cargo.toml --locked --example quality' || exit 2
echo checked >> "$CHECK_LOG"
exit "$CHECK_STATUS"
"#,
    )?;
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o700))?;
    let log = env._dir.path().join("calls");
    let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))?;
    let push = |refs: &[&str], status: &str| {
        Command::new("git")
            .current_dir(&repo.root)
            .args(["push", "origin"])
            .args(refs)
            .env("PATH", &path)
            .env("CHECK_LOG", &log)
            .env("CHECK_STATUS", status)
            .output()
    };
    let refs = ["HEAD:refs/heads/one", "HEAD:refs/heads/two"];
    assert!(!push(&refs, "1")?.status.success());
    assert!(repo.git(&["ls-remote", "--heads", "origin"])?.is_empty());
    let accepted = push(&refs, "0")?;
    assert!(accepted.status.success(), "{accepted:?}");
    assert!(push(&[":refs/heads/two"], "1")?.status.success());
    repo.git(&["commit", "--allow-empty", "-m", "second"])?;
    assert!(!push(&["HEAD^:refs/heads/other"], "0")?.status.success());
    assert_eq!(fs::read_to_string(log)?, "checked\nchecked\n");
    Ok(())
}

#[test]
fn real_competing_pushes_have_one_winner() -> Result<()> {
    let env = Sandbox::new()?;
    let barrier = Arc::new(Barrier::new(2));
    // Start both workers before joining either one at the barrier.
    let handles = [(0, env.a.clone()), (1, env.b.clone())].map(|(n, repo)| {
        let barrier = barrier.clone();
        thread::spawn(move || {
            let mut s = State::default();
            claim(&mut s, "UX-01", &format!("worker{n}"));
            barrier.wait();
            repo.cas(None, &s)
        })
    });
    let results = handles.map(|h| h.join().unwrap().unwrap());
    assert_eq!(results.iter().filter(|&&v| v).count(), 1);
    let (sha, mut s) = env.a.read()?;
    assert_eq!(s.claims.len(), 1);
    let stale = s.clone();
    claim(&mut s, "FMT-01", "third");
    assert!(env.a.cas(sha.as_deref(), &s)?);
    assert!(!env.b.cas(sha.as_deref(), &stale)?);
    assert_eq!(env.b.read()?.1.claims.len(), 2);
    Ok(())
}
#[cfg(unix)]
#[test]
fn unchanged_remote_rejection_is_not_a_race() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let env = Sandbox::new()?;
    let hook = env.remote.join("hooks/pre-receive");
    fs::write(&hook, "#!/bin/sh\nexit 1\n")?;
    fs::set_permissions(hook, fs::Permissions::from_mode(0o700))?;
    let mut s = State::default();
    claim(&mut s, "UX-01", "one");
    assert!(env.a.cas(None, &s).is_err());
    Ok(())
}
#[test]
fn candidate_checks_dirty_deleted_renamed_and_whitespace_paths() -> Result<()> {
    let env = Sandbox::new()?;
    let r = &env.a;
    r.git(&["switch", "-c", "work/one"])?;
    fs::write(r.root.join("outside"), "keep")?;
    r.git(&["add", "."])?;
    r.git(&["commit", "-m", "base"])?;
    let target = r.git(&["rev-parse", "HEAD"])?;
    fs::create_dir(r.root.join("owned"))?;
    fs::write(r.root.join("owned/new"), "new")?;
    r.git(&["add", "."])?;
    r.git(&["commit", "-m", "candidate"])?;
    let mut s = State::default();
    let mut c = claim(&mut s, "UX-01", "one");
    c.scope.paths = vec!["owned/".into()];
    r.candidate(&c, &target)?;
    fs::write(r.root.join("untracked"), "dirty")?;
    assert!(r.candidate(&c, &target).is_err());
    fs::remove_file(r.root.join("untracked"))?;
    r.git(&["mv", "outside", "owned/moved"])?;
    r.git(&["commit", "-m", "rename"])?;
    assert!(r.candidate(&c, &target).is_err());
    fs::write(r.root.join(" owned-leading"), "outside")?;
    r.git(&["add", "."])?;
    r.git(&["commit", "-m", "whitespace"])?;
    assert!(
        r.paths(&target, &r.git(&["rev-parse", "HEAD"])?)?
            .contains(&" owned-leading".into())
    );
    Ok(())
}
#[test]
fn identity_is_atomic_stable_and_unique_per_worktree() -> Result<()> {
    let env = Sandbox::new()?;
    let handles: [_; 4] = std::array::from_fn(|_| {
        let r = env.a.clone();
        thread::spawn(move || r.identity())
    });
    let ids = handles.map(|h| h.join().unwrap().unwrap());
    assert!(ids.iter().all(|v| v == &ids[0]));
    assert_ne!(ids[0], env.b.identity()?);
    fs::write(env.a.root.join("file"), "base")?;
    env.a.git(&["add", "."])?;
    env.a.git(&["commit", "-m", "base"])?;
    let path = env._dir.path().join("linked");
    env.a
        .git(&["worktree", "add", "-b", "linked", path.to_str().unwrap()])?;
    let linked = Repo {
        root: path,
        remote: "origin".into(),
    };
    assert_ne!(ids[0], linked.identity()?);
    Ok(())
}
#[test]
fn failed_verifier_stops_before_later_commands() -> Result<()> {
    let env = Sandbox::new()?;
    let commands = vec![
        vec!["git".into(), "not-a-real-subcommand".into()],
        vec!["touch".into(), "should-not-exist".into()],
    ];
    assert!(env.a.verify_commands(&commands).is_err());
    assert!(!env.a.root.join("should-not-exist").exists());
    let receipts = env
        .a
        .verify_commands(&[vec!["git".into(), "--version".into()]])?;
    assert_eq!(receipts[0].result, "pass");
    Ok(())
}
#[test]
fn lost_cas_reloads_and_reselects() -> Result<()> {
    use std::cell::RefCell;
    struct Racing {
        state: RefCell<State>,
        calls: RefCell<u32>,
    }
    impl Store for Racing {
        fn read(&self) -> Result<(Option<String>, State)> {
            Ok((
                Some(self.calls.borrow().to_string()),
                self.state.borrow().clone(),
            ))
        }
        fn cas(&self, _: Option<&str>, s: &State) -> Result<bool> {
            *self.calls.borrow_mut() += 1;
            if *self.calls.borrow() == 1 {
                claim(&mut self.state.borrow_mut(), "UX-01", "racer");
                return Ok(false);
            }
            *self.state.borrow_mut() = s.clone();
            Ok(true)
        }
    }
    let store = Racing {
        state: RefCell::new(State::default()),
        calls: RefCell::new(0),
    };
    let c = transact(&store, |s| {
        let id = if s.claims.is_empty() {
            "UX-01"
        } else {
            "FMT-01"
        };
        Ok(claim(s, id, "worker"))
    })?;
    assert_eq!(c.feature, "FMT-01");
    assert_eq!(store.state.borrow().claims.len(), 2);
    Ok(())
}

#[cfg(unix)]
fn setup_cli(
    env: &Sandbox,
) -> Result<impl Fn(&[&str]) -> std::io::Result<std::process::Output> + '_> {
    use std::{os::unix::fs::PermissionsExt, process::Command};
    fs::create_dir_all(env.a.root.join("docs/factory"))?;
    fs::create_dir_all(env.a.root.join("docs/alpha"))?;
    fs::write(
        env.a.root.join(POLICY_PATH),
        include_str!("../../../docs/factory/policy.json"),
    )?;
    fs::write(
        env.a.root.join(ROADMAP_PATH),
        include_str!("../../../docs/alpha/roadmap.json"),
    )?;
    env.a.git(&["switch", "-c", "main"])?;
    env.a.git(&["add", "."])?;
    env.a.git(&["commit", "-m", "accepted baseline"])?;
    env.a.git(&["push", "origin", "main"])?;
    env.a.git(&["switch", "-c", "work/one"])?;
    let bin = env._dir.path().join("bin");
    fs::create_dir(&bin)?;
    let gh = bin.join("gh");
    fs::write(
        &gh,
        r#"#!/bin/sh
case "$1:$2" in
  repo:view) printf '%s\n' '{"nameWithOwner":"panoptes-ai/mythic"}' ;;
  issue:view) if [ -f "$FACTORY_TEST_PROJECT.blocked" ]; then echo false; else echo true; fi ;;
  api:user) printf '%s\n' '{"login":"alice"}' ;;
  api:graphql)
    file="$FACTORY_TEST_PROJECT"
    case "$4" in
      *updateProjectV2ItemFieldValue*)
        [ ! -f "$file.fail" ] || exit 1
        case "$*" in
          *"project=proj -f field=status -f item=item-22 -f option=backlog") item=22; cp "$file.blocking-desktop" "$file" ;;
          *"project=proj -f field=status -f item=item-22 -f option=ready") item=22; cp "$file.restoring-desktop" "$file" ;;
          *"project=proj -f field=status -f item=item-23 -f option=backlog") item=23; cp "$file.blocking-input" "$file" ;;
          *"project=proj -f field=status -f item=item-23 -f option=ready") item=23; cp "$file.restoring-input" "$file" ;;
          *"project=proj -f field=status -f item=item-42 -f option=backlog") item=42; cp "$file.blocking-links" "$file" ;;
          *"project=proj -f field=status -f item=item-42 -f option=ready") item=42; cp "$file.restoring-links" "$file" ;;
          *"project=proj -f field=status -f item=item-43 -f option=backlog") item=43; cp "$file.blocking-freshness" "$file" ;;
          *"project=proj -f field=status -f item=item-43 -f option=ready") item=43; cp "$file.restoring-freshness" "$file" ;;
          *"project=proj -f field=status -f item=item-66 -f option=backlog") item=66; cp "$file.blocking-map" "$file" ;;
          *"project=proj -f field=status -f item=item-66 -f option=ready") item=66; cp "$file.restoring-map" "$file" ;;
          *"project=proj -f field=status -f item=item-36 -f option=backlog") item=36; cp "$file.blocking-events" "$file" ;;
          *"project=proj -f field=status -f item=item-36 -f option=ready") item=36; cp "$file.restoring-events" "$file" ;;
          *"project=proj -f field=status -f item=item-18 -f option=busy") item=18; cp "$file.claiming" "$file" ;;
          *"project=proj -f field=status -f item=item-19 -f option=backlog") item=19; cp "$file.blocking-concepts" "$file" ;;
          *"project=proj -f field=status -f item=item-112 -f option=backlog") item=112; cp "$file.blocking-guided" "$file" ;;
          *"project=proj -f field=status -f item=item-113 -f option=backlog") item=113; cp "$file.blocking-walkthrough" "$file" ;;
          *"project=proj -f field=status -f item=item-118 -f option=backlog") item=118; cp "$file.busy" "$file" ;;
          *"project=proj -f field=status -f item=item-18 -f option=ready") item=18; cp "$file.releasing" "$file" ;;
          *"project=proj -f field=status -f item=item-19 -f option=ready") item=19; cp "$file.restoring-concepts" "$file" ;;
          *"project=proj -f field=status -f item=item-112 -f option=ready") item=112; cp "$file.restoring-guided" "$file" ;;
          *"project=proj -f field=status -f item=item-113 -f option=ready") item=113; cp "$file.restoring-walkthrough" "$file" ;;
          *"project=proj -f field=status -f item=item-118 -f option=ready") item=118; cp "$file.ready" "$file" ;;
          *) exit 1 ;;
        esac
        printf '{"data":{"updateProjectV2ItemFieldValue":{"projectV2Item":{"id":"item-%s"}}}}\n' "$item" ;;
      *'field(name:"Status")'*)
        if [ -f "$file.race" ]; then
          git push -q origin HEAD:refs/heads/main || exit 1
        fi
        echo '{"data":{"organization":{"projectV2":{"id":"proj","field":{"id":"status","options":[{"name":"Ready","id":"ready"},{"name":"In progress","id":"busy"},{"name":"Backlog","id":"backlog"}]}}}}}' ;;
      *'archivedStates:[ARCHIVED,NOT_ARCHIVED]'*) cat "$file" ;;
      *) echo "Expected active and archived Project items" >&2; exit 1 ;;
    esac ;;
  pr:view) cat "$FACTORY_TEST_PR" ;;
  *) exit 1 ;;
esac
"#,
    )?;
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o700))?;
    let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))?;
    Ok(move |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_mythic-factory"))
            .args(args)
            .current_dir(env.a.root.join("docs"))
            .env("PATH", &path)
            .env_remove("GITHUB_ACTIONS")
            .env("FACTORY_TEST_PROJECT", env._dir.path().join("project.json"))
            .env("FACTORY_TEST_PR", env._dir.path().join("pr.json"))
            .output()
    })
}

#[cfg(unix)]
#[test]
fn cli_checks_maintenance_diff_only_for_current_head() -> Result<()> {
    let env = Sandbox::new()?;
    let invoke = setup_cli(&env)?;
    let pr_response = env._dir.path().join("pr.json");
    // Check the actual remote diff against the pinned policy and reject a stale head.
    let base = env.a.git(&["rev-parse", "HEAD"])?;
    fs::write(env.a.root.join("AGENTS.md"), "maintenance")?;
    env.a.git(&["add", "AGENTS.md"])?;
    env.a.git(&["commit", "-m", "maintenance"])?;
    env.a
        .git(&["push", "origin", "HEAD:refs/heads/maintenance"])?;
    let head = env.a.git(&["rev-parse", "HEAD"])?;
    let candidate = json!({"state":"OPEN", "baseRefName":"main", "isCrossRepository":false,
        "headRefOid":head, "labels":[{"name":"factory:maintenance"}]});
    fs::write(pr_response, serde_json::to_vec(&candidate)?)?;
    let stale = invoke(&["check", "--pr", "999", "--head", &base])?;
    assert!(!stale.status.success());
    assert!(String::from_utf8_lossy(&stale.stderr).contains("PR head changed"));
    let checked = invoke(&["check", "--pr", "999", "--head", &head])?;
    assert!(checked.status.success(), "{checked:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&checked.stdout)?["head"],
        head
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn cli_claim_heartbeat_release_uses_pinned_policy_and_shared_ledger() -> Result<()> {
    let env = Sandbox::new()?;
    let invoke = setup_cli(&env)?;
    let (policy, _) = fixtures();
    let nodes: Vec<_> = policy
        .features
        .iter()
        .map(|(id, p)| {
            json!({
                "isArchived":false,"fieldValueByName":{"name":"Ready"},"content":{
                    "number":p.issue,"title":format!("{id}: title"),"state":"OPEN",
                    "repository":{"nameWithOwner":REPOSITORY},
                    "labels":{"nodes":[{"name":"type:feature"}],"pageInfo":{"hasNextPage":false}}
                }
            })
        })
        .collect();
    let mut project = page(false, Value::Null);
    project["data"]["organization"]["projectV2"]["items"]["nodes"] = json!(nodes);
    let response = env._dir.path().join("project.json");
    fs::write(&response, serde_json::to_vec(&project)?)?;
    let pr_response = env._dir.path().join("pr.json");
    let status = invoke(&["status"])?;
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let status: Value = serde_json::from_slice(&status.stdout)?;
    assert_eq!(
        status["features"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["pickup_ready"] == true)
            .map(|r| r["feature"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "CDX-01", "CLD-01", "DSK-01", "DSK-02", "DSK-03", "FMT-01", "FMT-02", "FMT-03",
            "FMT-04", "GIT-01", "GIT-02", "GIT-03", "MAP-01", "MAP-02", "MAP-03", "MAP-04",
            "MAP-05", "MAP-07", "MAP-08", "RUN-01", "RUN-02", "RUN-03", "RUN-04", "RUN-05",
            "RUN-06", "SEC-01", "SEC-02", "SEC-03", "SEC-04", "SEC-05", "SEC-06", "UX-01", "UX-02",
            "UX-03", "UX-05", "UX-06", "UX-08"
        ]
    );
    // Give the fake Project the expected starting state for all mapped issues.
    let (_, features) = fixtures();
    // Each Project write changes one item. Track which protocol readers are blocked.
    for (suffix, protocol, blocked) in [
        ("ready", "Ready", &[][..]),
        ("blocking-desktop", "Ready", &[22]),
        ("blocking-input", "Ready", &[22, 23]),
        ("blocking-links", "Ready", &[22, 23, 42]),
        ("blocking-freshness", "Ready", &[22, 23, 42, 43]),
        ("blocking-map", "Ready", &[22, 23, 42, 43, 66]),
        ("blocking-events", "Ready", &[22, 23, 36, 42, 43, 66]),
        ("claiming", "In progress", &[22, 23, 36, 42, 43, 66]),
        (
            "blocking-concepts",
            "In progress",
            &[19, 22, 23, 36, 42, 43, 66],
        ),
        (
            "blocking-guided",
            "In progress",
            &[19, 22, 23, 36, 42, 43, 66, 112],
        ),
        (
            "blocking-walkthrough",
            "In progress",
            &[19, 22, 23, 36, 42, 43, 66, 112, 113],
        ),
        (
            "busy",
            "In progress",
            &[19, 22, 23, 36, 42, 43, 66, 112, 113, 118],
        ),
        (
            "restoring-desktop",
            "In progress",
            &[19, 23, 36, 42, 43, 66, 112, 113, 118],
        ),
        (
            "restoring-input",
            "In progress",
            &[19, 36, 42, 43, 66, 112, 113, 118],
        ),
        (
            "restoring-links",
            "In progress",
            &[19, 36, 43, 66, 112, 113, 118],
        ),
        (
            "restoring-freshness",
            "In progress",
            &[19, 36, 66, 112, 113, 118],
        ),
        ("restoring-map", "In progress", &[19, 36, 112, 113, 118]),
        ("restoring-events", "In progress", &[19, 112, 113, 118]),
        ("releasing", "Ready", &[19, 112, 113, 118]),
        ("restoring-concepts", "Ready", &[112, 113, 118]),
        ("restoring-guided", "Ready", &[113, 118]),
        ("restoring-walkthrough", "Ready", &[118]),
    ] {
        let nodes: Vec<_> = project_rows(&policy).into_iter().map(|(number, row)| {
            let title = row["title"].as_str().unwrap();
            let id = title.split_once(':').unwrap().0;
            let name = if number == 18 {
                protocol
            } else if !blocked.contains(&number) && features[id]["handoff"]["state"] == "ready" {
                "Ready"
            } else {
                "Backlog"
            };
            json!({"id":row["item"],"isArchived":id == "CLD-01","fieldValueByName":{"name":name},
                "content":{"number":number,"title":title,"state":"OPEN","repository":{"nameWithOwner":REPOSITORY},
                "labels":{"nodes":[{"name":"type:feature"}],"pageInfo":{"hasNextPage":false}}}})
        }).collect();
        project["data"]["organization"]["projectV2"]["items"]["nodes"] = json!(nodes);
        fs::write(
            response.with_extension(format!("json.{suffix}")),
            serde_json::to_vec(&project)?,
        )?;
    }
    let ready = response.with_extension("json.ready");
    let busy = response.with_extension("json.busy");
    fs::copy(&ready, &response)?;
    // The archived Ready card stays in the sync inventory but cannot be claimed.
    let deferred = invoke(&["claim", "--feature", "CLD-01"])?;
    assert!(!deferred.status.success());
    assert!(String::from_utf8_lossy(&deferred.stderr).contains("Requires open, active issue"));
    let result = invoke(&["claim", "--feature", "UX-01"])?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let result: Value = serde_json::from_slice(&result.stdout)?;
    let token = result["token"].as_str().unwrap();
    assert!(fs::read(&response)? == fs::read(&busy)?);
    assert_eq!(env.a.read()?.1.claims.len(), 1);
    assert!(!invoke(&["claim", "--feature", "UX-01"])?.status.success());
    assert!(
        !invoke(&["heartbeat", "--feature", "UX-01", "--token", "wrong"])?
            .status
            .success()
    );
    assert!(
        invoke(&["heartbeat", "--feature", "UX-01", "--token", token])?
            .status
            .success()
    );
    let fail = response.with_extension("json.fail");
    fs::write(&fail, "")?;
    assert!(
        invoke(&[
            "release",
            "--feature",
            "UX-01",
            "--token",
            token,
            "--note",
            "WIP preserved"
        ])?
        .status
        .success()
    );
    assert!(env.a.read()?.1.claims.is_empty());
    // An API failure cannot roll back release. Preview is read-only.
    let preview = invoke(&["sync-project"])?;
    assert!(preview.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&preview.stdout)?["changes"],
        json!([
            {"issue":22,"from":"Backlog","to":"Ready"},
            {"issue":23,"from":"Backlog","to":"Ready"},
            {"issue":42,"from":"Backlog","to":"Ready"},
            {"issue":43,"from":"Backlog","to":"Ready"},
            {"issue":66,"from":"Backlog","to":"Ready"},
            {"issue":36,"from":"Backlog","to":"Ready"},
            {"issue":18,"from":"In progress","to":"Ready"},
            {"issue":19,"from":"Backlog","to":"Ready"},
            {"issue":112,"from":"Backlog","to":"Ready"},
            {"issue":113,"from":"Backlog","to":"Ready"},
            {"issue":118,"from":"Backlog","to":"Ready"}
        ])
    );
    assert!(!invoke(&["sync-project", "--apply"])?.status.success());
    fs::remove_file(&fail)?;
    let blocked = response.with_extension("json.blocked");
    fs::write(&blocked, "")?;
    assert!(!invoke(&["sync-project", "--apply"])?.status.success());
    assert!(fs::read(&response)? == fs::read(&busy)?);
    fs::remove_file(blocked)?;
    let race = response.with_extension("json.race");
    fs::write(&race, "")?;
    env.a
        .git(&["commit", "--allow-empty", "-m", "advance target"])?;
    let stale = invoke(&["sync-project", "--apply"])?;
    assert!(!stale.status.success());
    assert!(String::from_utf8_lossy(&stale.stderr).contains("Factory changed"));
    assert!(fs::read(&response)? == fs::read(&busy)?);
    fs::remove_file(race)?;
    assert!(invoke(&["sync-project", "--apply"])?.status.success());
    assert!(fs::read(&response)? == fs::read(&ready)?);
    // Merge reconciliation runs from main without the original owner's token.
    assert!(invoke(&["claim", "--feature", "UX-01"])?.status.success());
    let (parent, mut state) = env.a.read()?;
    // Deterministically establish an unambiguously pre-merge claim; no clock sleep.
    state.claims.get_mut("UX-01").unwrap().updated -= 1;
    assert!(env.a.cas(parent.as_deref(), &state)?);
    let mut pr = merged_pr();
    pr["mergedAtSeconds"] = json!(mythic_factory::app::now()?);
    fs::write(&pr_response, serde_json::to_vec(&pr)?)?;
    env.a.git(&["switch", "main"])?;
    env.a.git(&["merge", "--ff-only", "work/one"])?;
    let result = invoke(&["reconcile-merge", "--pr", "999"])?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(env.a.read()?.1.claims.is_empty());
    let ledger = env.a.read()?.0;
    assert!(
        invoke(&["reconcile-merge", "--pr", "999"])?
            .status
            .success()
    );
    assert_eq!(env.a.read()?.0, ledger);
    // Proposed local policy cannot authorize an unprepared feature.
    fs::write(env.a.root.join(POLICY_PATH), "not valid JSON")?;
    assert!(invoke(&["status"])?.status.success());
    Ok(())
}

fn merged_pr() -> Value {
    json!({"state":"MERGED","isCrossRepository":false,"baseRefName":"main",
        "headRefName":"work/one","headRefOid":"head","mergedAtSeconds":120,
        "closingIssuesReferences":[{"url":"https://github.com/panoptes-ai/mythic/issues/18"}],
        "url":"https://github.com/panoptes-ai/mythic/pull/999"})
}

#[test]
fn merged_accepted_candidate_completes_and_retry_is_noop() {
    let (_, features) = fixtures();
    let mut s = State::default();
    let c = claim(&mut s, "UX-01", "one");
    s.integrate(&features["UX-01"], &owner(&c), slot(&c), 110)
        .unwrap();
    let result = s.reconcile_merge(&features, &merged_pr(), 130).unwrap();
    assert_eq!(result["completed"], "UX-01");
    assert!(s.claims.is_empty() && s.integration.is_none());
    let events = s.events.len();
    s.reconcile_merge(&features, &merged_pr(), 140).unwrap();
    assert_eq!(s.events.len(), events);
    s.validate().unwrap();
}

#[test]
fn incomplete_merge_releases_only_matching_claim_and_preserves_evidence() {
    let (_, features) = fixtures();
    for integrated in [false, true] {
        let mut s = State::default();
        let c = claim(&mut s, "UX-01", "one");
        let other = claim(&mut s, "FMT-01", "two");
        if integrated {
            s.integrate(&features["UX-01"], &owner(&c), slot(&c), 110)
                .unwrap();
        } else {
            s.integrate(&features["FMT-01"], &owner(&other), slot(&other), 110)
                .unwrap();
        }
        let mut pr = merged_pr();
        pr["headRefOid"] = json!("unverified-head");
        let result = s.reconcile_merge(&features, &pr, 130).unwrap();
        assert_eq!(result["acceptance"], "incomplete");
        assert!(!s.claims.contains_key("UX-01"));
        assert!(s.claims.contains_key("FMT-01"));
        assert_eq!(s.integration.is_some(), !integrated);
        let event = s.events.last().unwrap().to_string();
        assert!(event.contains("merged-incomplete") && event.contains(&c.token));
        s.validate().unwrap();
    }
}

#[test]
fn invalid_or_delayed_merge_cannot_release_ownership() {
    let (_, features) = fixtures();
    let mut s = State::default();
    claim(&mut s, "UX-01", "one");
    for (key, value) in [
        ("state", json!("CLOSED")),
        ("baseRefName", json!("other")),
        ("isCrossRepository", json!(true)),
        ("mergedAtSeconds", json!(99)),
        ("mergedAtSeconds", json!(100)),
        ("mergedAtSeconds", json!(131)),
        ("mergedAtSeconds", Value::Null),
        ("url", Value::Null),
    ] {
        let mut pr = merged_pr();
        pr[key] = value;
        let before = serde_json::to_value(&s).unwrap();
        assert!(s.reconcile_merge(&features, &pr, 130).is_err());
        assert_eq!(serde_json::to_value(&s).unwrap(), before);
    }
    let mut pr = merged_pr();
    pr["headRefName"] = json!("unrelated");
    s.reconcile_merge(&features, &pr, 130).unwrap();
    assert!(s.claims.contains_key("UX-01"));
}

fn project_rows(policy: &Policy) -> BTreeMap<u64, Value> {
    policy
        .features
        .iter()
        .map(|(id, p)| (id, &p.issue))
        .chain(&policy.backlog_issues)
        .map(|(id, &issue)| {
            (
                issue,
                json!({
                    "item":format!("item-{issue}"),"title":format!("{id}: title"),
                    "labels":["type:feature"],"state":"OPEN","archived":false,"status":null
                }),
            )
        })
        .collect()
}

#[test]
fn project_tracks_ownership_conflicts_and_integration_even_when_phase_is_stale() -> Result<()> {
    let (policy, features) = fixtures();
    let mut state = State::default();
    let rows = project_rows(&policy);
    let status = |s: &State, issue| {
        mythic_factory::project::plan(&policy, &features, s, &rows)
            .unwrap()
            .into_iter()
            .find(|change| change.issue == issue)
            .unwrap()
            .to
    };
    assert_eq!(status(&state, 25), "Ready");
    let c = claim(&mut state, "FMT-01", "one");
    assert_eq!(status(&state, 24), "In progress");
    assert_eq!(status(&state, 25), "Backlog");
    let o = owner(&c);
    state.integrate(&features["FMT-01"], &o, slot(&c), 110)?;
    assert_eq!(status(&state, 24), "In review");
    let mut request = change("unintegrate", &o);
    request.feature = "FMT-01";
    state.change(&request)?;
    assert_eq!(status(&state, 24), "In progress");
    request.operation = "release";
    state.change(&request)?;
    assert_eq!(status(&state, 24), "Ready");
    assert_eq!(status(&state, 25), "Ready");
    Ok(())
}

#[test]
fn project_repairs_drift_without_granting_unreviewed_work() -> Result<()> {
    use mythic_factory::project::plan;
    let (policy, mut features) = fixtures();
    let mut state = State::default();
    let mut rows = project_rows(&policy);
    assert_eq!(rows.len(), features.len());
    let c = claim(&mut state, "UX-01", "one");
    state.reconcile_merge(&features, &merged_pr(), 130)?;
    assert!(!state.claims.contains_key(&c.feature));
    rows.get_mut(&18).unwrap()["status"] = json!("Done");
    rows.get_mut(&21).unwrap()["state"] = json!("CLOSED");
    rows.get_mut(&24).unwrap()["archived"] = json!(true);
    features.get_mut("FMT-02").unwrap()["handoff"]["prerequisite_artifacts"][0]["accepted"] =
        json!(false);
    // Simulate a registered scope whose handoff is still awaiting review.
    features.get_mut("SEC-01").unwrap()["handoff"]["state"] = json!("blocked");
    rows.insert(999, json!({"title":"UX-01: unrelated"}));
    let changes = plan(&policy, &features, &state, &rows)?;
    let status = |n| changes.iter().find(|u| u.issue == n).map(|u| u.to);
    assert_eq!(status(18), Some("Ready"));
    assert_eq!(status(21), Some("Backlog"));
    assert_eq!(status(24), None);
    assert_eq!(status(25), Some("Backlog"));
    assert_eq!(status(30), Some("Backlog"));
    assert_eq!(status(19), Some("Ready"));
    assert_eq!(status(113), Some("Ready"));
    assert_eq!(status(118), Some("Ready"));
    assert_eq!(status(999), None);
    for update in changes {
        rows.get_mut(&update.issue).unwrap()["status"] = json!(update.to);
    }
    assert!(plan(&policy, &features, &state, &rows)?.is_empty());
    rows.get_mut(&18).unwrap()["title"] = json!("UX-02: wrong");
    assert!(plan(&policy, &features, &state, &rows).is_err());
    rows.remove(&18);
    assert!(plan(&policy, &features, &state, &rows).is_err());
    Ok(())
}

#[test]
fn completed_issue_stays_done_after_event_rotation_and_reload() -> Result<()> {
    let (policy, features) = fixtures();
    let mut rows = project_rows(&policy);
    let mut state = State::default();
    let c = claim(&mut state, "UX-01", "one");
    state.integrate(&features["UX-01"], &owner(&c), slot(&c), 110)?;
    state.reconcile_merge(&features, &merged_pr(), 130)?;
    let mut legacy = serde_json::to_value(state)?;
    legacy.as_object_mut().unwrap().remove("completed");
    let mut state: State = serde_json::from_value(legacy)?;
    state.restore_completions(|_| unreachable!())?;
    rows.get_mut(&18).unwrap()["status"] = json!("Ready");
    rows.get_mut(&18).unwrap()["state"] = json!("CLOSED");
    let done = |s: &State| {
        mythic_factory::project::plan(&policy, &features, s, &rows)
            .unwrap()
            .iter()
            .any(|u| u.issue == 18 && u.to == "Done")
    };
    assert!(done(&state));
    let other = claim(&mut state, "FMT-01", "two");
    let o = owner(&other);
    let mut heartbeat = change("heartbeat", &o);
    heartbeat.feature = "FMT-01";
    for now in 140..245 {
        heartbeat.now = now;
        state.change(&heartbeat)?;
    }
    assert_eq!(state.events.len(), 100);
    assert!(done(&serde_json::from_value(serde_json::to_value(state)?)?));
    Ok(())
}

#[test]
fn legacy_history_recovers_evicted_completion_but_respects_newer_claims() -> Result<()> {
    let event = |id, operation| json!({"feature":id,"operation":operation});
    let mut history = vec![event("FMT-02", "complete"), event("FMT-03", "complete")];
    history.extend((0..140).map(|at| json!({"feature":"UX-01","operation":"heartbeat","at":at})));
    history.push(event("FMT-03", "claim"));
    let snapshot = |depth| {
        let end: usize = history.len() - depth;
        State {
            completed: None,
            events: history[end.saturating_sub(100)..end].to_vec(),
            ..State::default()
        }
    };
    let mut state = snapshot(0);
    assert!(state.restore_completions(|_| Ok(State::default())).is_err());
    assert!(state.completed.is_none());
    state.restore_completions(|depth| Ok(snapshot(depth)))?;
    let index = state.completed.unwrap();
    assert!(index.contains("FMT-02"));
    assert!(!index.contains("FMT-03"));
    Ok(())
}
