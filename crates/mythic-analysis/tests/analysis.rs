// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Host bindings and hand-annotated expectations are independent of the parser.
use std::fs;

use mythic_analysis::{Analysis, Binding, Cues, Declarations, Draft, Kind, Provider, Statement};
use mythic_inventory::{Entry, Freshness, Metadata, Outcome, Project, Relationship, Skip};
use mythic_relationships::{
    Author, Basis, Confidence, Context, Endpoint, Error, Input, InputKind, Reference, Relation,
    Role,
};
use mythic_store::{Snapshot, Store, content_id};
use serde_json::{Value, json};
use tempfile::{TempDir, tempdir};

mod egress;

const SCOPE: &str = "urn:uuid:00000000-0000-4000-8000-000000000099";
const CATALOG: &str = include_str!("../fixtures/catalog.rs");
const WORKER: &str = include_str!("../fixtures/worker.txt");
const LOOM: &str = include_str!("../fixtures/assembly.loom");
const OPERATOR: &str = include_str!("../fixtures/operator.txt");
const AGENT: &str = include_str!("../fixtures/agent.txt");

fn key(n: u32) -> Reference {
    Reference {
        id: format!("urn:uuid:00000000-0000-4000-8000-{n:012}"),
        revision: 1,
    }
}

fn binding(record: u32, source: u32, target: u32, role: Role, evidence: u32) -> Binding {
    Binding {
        record: key(record),
        subject: Endpoint {
            record: key(source),
            role: Role::Component,
        },
        object: Endpoint {
            record: key(target),
            role,
        },
        evidence: key(evidence),
    }
}

fn resolve(kind: Kind, link: &Relationship) -> Option<Binding> {
    match (kind, link.from.path.as_str()) {
        (Kind::Owns, "catalog.rs") => Some(binding(20, 1, 5, Role::Concern, 10)),
        (Kind::Owns, "pipeline/worker.py") => Some(binding(21, 2, 5, Role::Concern, 11)),
        (Kind::Flow, "pipeline/worker.py") => Some(binding(22, 2, 3, Role::Component, 11)),
        _ => None,
    }
}

fn statements() -> [Statement; 2] {
    [
        Statement {
            binding: binding(23, 4, 6, Role::Decision, 12),
            author: Author::Human(key(90).id),
            relation: Relation::Decides,
            confidence: Confidence::High,
        },
        Statement {
            binding: binding(24, 4, 3, Role::Component, 13),
            author: Author::Agent(key(91).id),
            relation: Relation::Flow,
            confidence: Confidence::Low,
        },
    ]
}

fn draft(analysis: &Analysis) -> Draft<'_> {
    analysis.draft(SCOPE, resolve, statements()).unwrap()
}

fn record(id: u32, kind: &str, text: &str) -> Value {
    json!({"schema_version":0, "id":key(id).id, "revision":1, "kind":kind,
        "classification":"explicit", "lifecycle":"proposed", "text":text,
        "observed_at":"2026-12-01T12:00:00Z", "sources":[]})
}

fn records(draft: &Draft<'_>, inputs: &[Input<'_>]) -> Vec<Value> {
    let mut rows = vec![
        record(1, "responsibility", "Café"),
        record(2, "responsibility", "Mirror"),
        record(3, "responsibility", "Ledger"),
        record(4, "responsibility", "Loom"),
        record(5, "responsibility", "Pricing"),
        record(6, "decision", "Dispatch window"),
    ];
    for (n, input) in (10..).zip(inputs) {
        let mut row = record(n, "evidence", "Approved fixture");
        row["availability"] = json!("available");
        row["verification"] = json!("observed");
        row["content_id"] = json!(content_id(input.bytes));
        rows.push(row);
    }
    let expected = [
        (20, 1, 5, "implements", "Café may implement pricing"),
        (21, 2, 5, "implements", "Mirror may implement pricing"),
        (22, 2, 3, "affects", "Mirror may affect Ledger"),
        (23, 4, 6, "affects", "Loom influences the dispatch window"),
        (24, 4, 3, "affects", "Loom may affect Ledger"),
    ];
    assert_eq!(draft.source_ids().len(), expected.len());
    for ((id, digest), (n, a, b, predicate, text)) in draft.source_ids().zip(expected) {
        assert_eq!(id, &key(n));
        let mut row = record(n, "relationship", text);
        row["subject"] = json!(key(a));
        row["object"] = json!(key(b));
        row["predicate"] = json!(predicate);
        row["sources"] = json!([{"reference":"opaque:annotation","content_id":digest}]);
        if n < 23 {
            row["classification"] = json!("inferred");
        }
        rows.push(row);
    }
    rows
}

struct Fixture {
    root: TempDir,
    project: Project,
    analysis: Analysis,
    records: Snapshot,
    inputs: Vec<Input<'static>>,
}

fn scan(project: &mut Project) -> Analysis {
    Analysis::run(
        &project.scan(|path, _| path != "private").unwrap(),
        &Declarations,
    )
}

impl Fixture {
    fn new() -> Self {
        Self::with(|_| {})
    }

    fn with(edit: impl FnOnce(&mut Vec<Value>)) -> Self {
        let root = tempdir().unwrap();
        let path = root.path().canonicalize().unwrap();
        fs::create_dir(path.join(".git")).unwrap();
        fs::write(path.join(".git/HEAD"), "ab12".repeat(10)).unwrap();
        fs::write(
            path.join(".git/index"),
            include_bytes!("../../mythic-inventory/fixtures/empty-index"),
        )
        .unwrap();
        fs::create_dir(path.join("pipeline")).unwrap();
        for (name, text) in [
            ("catalog.rs", CATALOG),
            ("pipeline/worker.py", WORKER),
            ("assembly.loom", LOOM),
            ("private", CATALOG),
            ("bundle.generated.js", WORKER),
            (".hidden", WORKER),
        ] {
            fs::write(path.join(name), text).unwrap();
        }
        let input = |n, kind, text: &'static str| Input {
            evidence: key(n),
            kind,
            bytes: text.as_bytes(),
            freshness: Freshness::Current,
        };
        let inputs = vec![
            input(10, InputKind::Source { path: "catalog.rs" }, CATALOG),
            input(
                11,
                InputKind::Source {
                    path: "pipeline/worker.py",
                },
                WORKER,
            ),
            input(12, InputKind::Statement, OPERATOR),
            input(13, InputKind::Statement, AGENT),
        ];
        let store = Store::create(&path).unwrap();
        let mut project = Project::open(&path, Metadata::GitAndStore).unwrap();
        let mut rows = records(&draft(&scan(&mut project)), &inputs);
        edit(&mut rows);
        store
            .publish(
                store.read().unwrap().id(),
                &serde_json::to_vec(&rows).unwrap(),
                |_| true,
            )
            .unwrap();
        let analysis = scan(&mut project);
        Self {
            root,
            analysis,
            project,
            records: store.read().unwrap(),
            inputs,
        }
    }

    fn context(&self) -> Context<'_> {
        Context {
            scope: SCOPE,
            project: &self.project,
            report: self.analysis.report(),
            records: &self.records,
            inputs: &self.inputs,
        }
    }

    fn error(&self) -> Error {
        draft(&self.analysis)
            .validate(&self.context())
            .err()
            .expect("expected rejection")
    }
}

#[test]
fn exact_source_spans_retain_competing_owners_and_direction() {
    let f = Fixture::new();
    let ctx = f.context();
    let checked = draft(&f.analysis).validate(&ctx).unwrap();
    let expected = [
        (Relation::Owns, 1, 5, "catalog.rs", 10, 207..212, 218..225),
        (
            Relation::Owns,
            2,
            5,
            "pipeline/worker.py",
            11,
            27..33,
            39..46,
        ),
        (
            Relation::Flow,
            2,
            3,
            "pipeline/worker.py",
            11,
            49..55,
            68..74,
        ),
    ];
    assert_eq!(checked.assertions().len(), 5);
    for (claim, (relation, s, t, path, id, a, b)) in checked.assertions().zip(expected) {
        assert_eq!(claim.author, &Author::Analyzer);
        assert_eq!(claim.relation, relation);
        assert_eq!(claim.subject.record, key(s));
        assert_eq!(claim.object.record, key(t));
        let Basis::Inference { rule, from, to } = claim.basis else {
            panic!("missing inference")
        };
        assert_eq!(rule, "source/declarations/v1");
        for (anchor, range) in [(from, a), (to, b)] {
            assert_eq!(anchor.path, path);
            assert_eq!(anchor.evidence, key(id));
            assert_eq!(anchor.start..anchor.end, range);
            assert_eq!(
                anchor.digest,
                content_id(if id == 10 { CATALOG } else { WORKER }.as_bytes())
            );
        }
    }
    assert!(
        checked
            .assertions()
            .all(|a| a.portable["lifecycle"] == "proposed")
    );
    let doc: Value = serde_json::from_slice(&checked.to_json().unwrap()).unwrap();
    assert_eq!(doc["scope"], SCOPE);
    assert_eq!(doc["generation"], ctx.report.revision().unwrap().generation);
}

#[test]
fn unsupported_stack_keeps_human_authority_and_agent_flow_as_statements() {
    let f = Fixture::new();
    let ctx = f.context();
    let checked = draft(&f.analysis).validate(&ctx).unwrap();
    let mut statements = checked.assertions().skip(3);
    let human = statements.next().unwrap();
    assert_eq!(human.relation, Relation::Decides);
    assert_eq!(human.author, &Author::Human(key(90).id));
    assert!(matches!(human.basis,Basis::Statement(k) if *k==key(12)));
    let agent = statements.next().unwrap();
    assert_eq!(agent.relation, Relation::Flow);
    assert_eq!(agent.author, &Author::Agent(key(91).id));
    assert!(matches!(agent.basis,Basis::Statement(k) if *k==key(13)));
}

#[test]
fn coverage_distinguishes_no_rule_exclusions_and_unresolved_cues() {
    let f = Fixture::new();
    let report = f.analysis.report();
    assert_eq!(
        report.findings().coverage["assembly.loom"],
        Outcome::Unsupported
    );
    assert_eq!(
        report.listing().entries["private"],
        Entry::Skipped(Skip::Denied)
    );
    assert_eq!(
        report.listing().entries["bundle.generated.js"],
        Entry::Skipped(Skip::Generated)
    );
    assert!(report.listing().omissions.contains_key(&Skip::Private));
    let empty = f.analysis.draft(SCOPE, |_, _| None, []).unwrap();
    assert_eq!(empty.unmapped(), 3);
    assert_eq!(empty.validate(&f.context()).unwrap().assertions().len(), 0);
}

#[test]
fn silent_source_edit_fences_an_in_flight_draft_even_after_restoration() {
    let mut f = Fixture::new();
    let pending = draft(&f.analysis);
    let path = f.root.path().join("catalog.rs");
    fs::write(&path, "Café owns Billing").unwrap();
    scan(&mut f.project);
    assert_eq!(pending.validate(&f.context()).err(), Some(Error::Stale));
    fs::write(path, CATALOG).unwrap();
    let restored = scan(&mut f.project);
    assert_eq!(pending.validate(&f.context()).err(), Some(Error::Stale));
    let ctx = Context {
        report: restored.report(),
        ..f.context()
    };
    assert_eq!(pending.validate(&ctx).err(), Some(Error::WrongRevision));
    draft(&restored).validate(&ctx).unwrap();
}

#[test]
fn lost_events_make_evidence_unknown() {
    let f = Fixture::new();
    f.project.invalidator().unwrap().invalidate();
    assert_eq!(f.error(), Error::UnknownFreshness);
}

#[test]
fn same_role_cannot_substitute_a_different_subject() {
    let f = Fixture::with(|rows| rows[10]["subject"] = json!(key(2)));
    assert_eq!(f.error(), Error::IncompatibleEndpoint);
}

#[test]
fn newer_endpoint_revision_prevents_reusing_old_claims() {
    let f = Fixture::with(|rows| {
        let mut update = record(5, "responsibility", "Pricing and taxes");
        update["revision"] = json!(2);
        rows.push(update);
    });
    assert_eq!(f.error(), Error::Stale);
}

#[test]
fn adoption_cannot_ride_along_with_a_proposal() {
    for lifecycle in ["accepted", "proposed"] {
        let f = Fixture::with(|rows| {
            rows[10]["lifecycle"] = json!(lifecycle);
            rows[10]["adoption"] =
                json!({"actor":key(90).id,"basis":"explicit-adoption","reference":key(12)});
        });
        assert_eq!(f.error(), Error::InvalidHistory);
    }
}

#[test]
fn unapproved_statement_bytes_cannot_support_authority() {
    let mut f = Fixture::new();
    f.inputs[2].bytes = b"private-canary";
    assert_eq!(f.error(), Error::DigestMismatch);
}

#[test]
fn authority_cannot_come_from_an_analyzer_and_testimony_cannot_prove_execution() {
    let f = Fixture::new();
    let [mut authority, mut flow] = statements();
    authority.author = Author::Analyzer;
    flow.relation = Relation::ObservedFlow;
    assert_eq!(
        f.analysis.draft(SCOPE, resolve, [authority]).err(),
        Some(Error::InvalidProvenance)
    );
    assert_eq!(
        f.analysis.draft(SCOPE, resolve, [flow]).err(),
        Some(Error::MissingObservation)
    );
}

#[test]
fn duplicate_binding_cannot_overwrite_a_competing_claim() {
    let f = Fixture::new();
    let result = f
        .analysis
        .draft(SCOPE, |_, _| Some(binding(20, 1, 5, Role::Concern, 10)), []);
    assert_eq!(result.err(), Some(Error::AmbiguousIdentity));
}

fn local(files: &[(&str, &str)], provider: &dyn Provider) -> Analysis {
    let root = tempdir().unwrap();
    for (name, text) in files {
        fs::write(root.path().join(name), text).unwrap();
    }
    let mut project = Project::open(&root.path().canonicalize().unwrap(), Metadata::Skip).unwrap();
    Analysis::run(&project.scan(|_, _| true).unwrap(), provider)
}

#[test]
fn imports_and_instructions_cannot_prove_execution_or_authority() {
    let a = local(
        &[(
            "main.c",
            "#include \"queue.h\"\nimport Ledger\nGateway decides Admin\n# Gateway owns Pricing grant access",
        )],
        &Declarations,
    );
    assert_eq!(a.cues().len(), 0);
}

#[test]
fn overflow_rolls_back_the_whole_source_and_preserves_later_files() {
    let text = "Gateway owns Pricing\n".repeat(257);
    let a = local(
        &[("a", &text), ("b", "   // Å forwards to Z\r\n")],
        &Declarations,
    );
    assert_eq!(a.report().findings().coverage["a"], Outcome::OutputLimit);
    assert_eq!(a.cues().len(), 1);
    let (kind, link) = a.cues().next().unwrap();
    assert_eq!(kind, Kind::Flow);
    assert_eq!(link.from.path, "b");
    assert_eq!(link.from.range, 6..8);
}

#[test]
fn a_bad_provider_batch_cannot_shift_types_onto_later_spans() {
    struct Custom;
    impl Provider for Custom {
        fn rule(&self) -> &'static str {
            "custom/v1"
        }
        fn analyze(&self, path: &str, _: &str, cues: &mut Cues<'_, '_>) -> Outcome {
            if path == "a" {
                assert!(cues.infer(Kind::Owns, 0..1, 2..4));
                assert!(!cues.infer(Kind::Owns, 0..1, 2..3));
            } else {
                assert!(cues.infer(Kind::Flow, 0..1, 2..3));
            }
            Outcome::Analyzed
        }
    }
    let a = local(&[("a", "A É"), ("b", "B>C")], &Custom);
    assert_eq!(a.report().findings().coverage["a"], Outcome::InvalidOutput);
    assert_eq!(
        a.cues()
            .map(|(k, l)| (k, l.from.path.as_str()))
            .collect::<Vec<_>>(),
        [(Kind::Flow, "b")]
    );
}

#[test]
fn unreadable_source_remains_a_coverage_gap() {
    use std::os::unix::fs::PermissionsExt;
    let mut f = Fixture::new();
    let path = f.root.path().join("catalog.rs");
    fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
    let a = scan(&mut f.project);
    assert!(matches!(
        a.report().listing().entries["catalog.rs"],
        Entry::Skipped(Skip::Permissions | Skip::Unreadable)
    ));
}

#[test]
fn no_checkout_revision_allows_coverage_but_no_current_claims() {
    let root = tempdir().unwrap();
    let path = root.path().canonicalize().unwrap();
    fs::write(path.join("catalog.rs"), CATALOG).unwrap();
    let mut project = Project::open(&path, Metadata::Skip).unwrap();
    let analysis = scan(&mut project);
    assert_eq!(analysis.cues().len(), 1);
    let f = Fixture::new();
    let context = Context {
        project: &project,
        report: analysis.report(),
        ..f.context()
    };
    let draft = analysis.draft(SCOPE, resolve, []).unwrap();
    assert_eq!(
        draft.validate(&context).err(),
        Some(Error::UnknownFreshness)
    );
}

#[test]
fn wrong_scope_cannot_reuse_inference_even_at_the_same_generation() {
    let f = Fixture::new();
    let other = key(98);
    let ctx = Context {
        scope: &other.id,
        ..f.context()
    };
    assert_eq!(
        draft(&f.analysis).validate(&ctx).err(),
        Some(Error::WrongRevision)
    );
}

#[test]
fn excessive_statements_stop_at_the_first_overflow() {
    let analysis = local(&[("assembly.loom", LOOM)], &Declarations);
    let statements = (0..).map(|id| {
        assert!(id <= 256);
        Statement {
            binding: binding(1000 + id, 4, 6, Role::Decision, 12),
            author: Author::Human(key(90).id),
            relation: Relation::Decides,
            confidence: Confidence::Low,
        }
    });
    assert_eq!(
        analysis.draft(SCOPE, resolve, statements).err(),
        Some(Error::Limit)
    );
}
