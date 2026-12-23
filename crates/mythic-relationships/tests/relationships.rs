// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Disposable MAP-01 captures of synthetic packages with identical bytes.
use mythic_inventory::{CIncludes, Freshness, Metadata, Project, Report};
use mythic_relationships::{
    Author, Basis, Challenge, Confidence, Context, Endpoint, Error, Input, InputKind, Reference,
    Relation, Role, View, annotation_content_id,
};
use mythic_store::{Snapshot, Store};
use serde_json::{Value, json};
use std::fs;
use tempfile::{TempDir, tempdir};

const RECORDS: &[u8] = include_bytes!("../fixtures/records.json");
const DOCUMENT: &[u8] = include_bytes!("../fixtures/relationships.json");
const MAIN: &[u8] = include_bytes!("../fixtures/include.txt");
const HEADER: &[u8] = include_bytes!("../fixtures/header.txt");
const SCOPE: &str = "urn:uuid:00000000-0000-4000-8000-000000000090";

fn key(n: u32) -> Reference {
    Reference {
        id: format!("urn:uuid:00000000-0000-4000-8000-{n:012}"),
        revision: 1,
    }
}

fn document() -> Value {
    serde_json::from_slice(DOCUMENT).unwrap()
}

struct Fixture {
    root: TempDir,
    records: Snapshot,
    project: Project,
    report: Report,
    inputs: Vec<Input<'static>>,
}

fn capture(project: &mut Project) -> Report {
    project.scan(|_, _| true).unwrap().analyze(Some(&CIncludes))
}

impl Fixture {
    fn new() -> Self {
        Self::with_records(RECORDS)
    }

    fn with_records(bytes: &[u8]) -> Self {
        let root = tempdir().unwrap();
        let path = root.path().canonicalize().unwrap();
        fs::create_dir(path.join(".git")).unwrap();
        fs::write(path.join(".git/HEAD"), "ab12".repeat(10)).unwrap();
        fs::write(
            path.join(".git/index"),
            include_bytes!("../../mythic-inventory/fixtures/empty-index"),
        )
        .unwrap();
        for package in ["north", "south"] {
            let dir = path.join(package);
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("main.c"), MAIN).unwrap();
            fs::write(dir.join("queue.h"), HEADER).unwrap();
        }
        let store = Store::create(&path).unwrap();
        store
            .publish(store.read().unwrap().id(), bytes, |_| true)
            .unwrap();
        let records = store.read().unwrap();
        let mut project = Project::open(&path, Metadata::GitAndStore).unwrap();
        let report = capture(&mut project);
        let input = |n, kind, bytes| Input {
            evidence: key(n),
            kind,
            bytes,
            freshness: Freshness::Current,
        };
        let inputs = vec![
            input(
                10,
                InputKind::Source {
                    path: "north/main.c",
                },
                MAIN,
            ),
            input(
                11,
                InputKind::Source {
                    path: "north/queue.h",
                },
                HEADER,
            ),
            input(
                12,
                InputKind::Statement,
                include_bytes!("../fixtures/review.txt"),
            ),
            input(
                13,
                InputKind::Observation { assertion: key(28) },
                include_bytes!("../fixtures/observation.txt"),
            ),
            input(
                16,
                InputKind::Statement,
                include_bytes!("../fixtures/alternative.txt"),
            ),
        ];
        Self {
            root,
            records,
            project,
            report,
            inputs,
        }
    }

    fn context(&self) -> Context<'_> {
        Context {
            scope: SCOPE,
            project: &self.project,
            report: &self.report,
            records: &self.records,
            inputs: &self.inputs,
        }
    }

    fn error(&self, bytes: &[u8]) -> Error {
        self.context()
            .validate(bytes, View::Current)
            .err()
            .expect("expected rejection")
    }
}

#[test]
fn round_trip_preserves_the_complete_document_and_original_v0_records() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let first = context.validate(DOCUMENT, View::Current).unwrap();
    let encoded = first.to_json().unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&encoded).unwrap(),
        document()
    );
    let second = context.validate(&encoded, View::Current).unwrap();
    assert_eq!(second.to_json().unwrap(), encoded);
    let records: Value = serde_json::from_slice(RECORDS).unwrap();
    assert_eq!(
        records,
        serde_json::from_slice::<Value>(&fixture.records.export().unwrap()).unwrap()
    );
    assert!(
        second
            .assertions()
            .all(|a| records.as_array().unwrap().contains(a.portable))
    );
}

#[test]
fn grouping_crosses_only_adjacent_boundary_levels() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let checked = context.validate(DOCUMENT, View::Current).unwrap();
    let group: Vec<_> = checked
        .assertions()
        .filter(|a| a.relation == Relation::PartOf)
        .collect();
    assert_eq!(group.len(), 3);
    for a in &group[..2] {
        assert_eq!(a.subject.role, Role::Component);
        assert_eq!(
            a.object,
            &Endpoint {
                record: key(3),
                role: Role::Application
            }
        );
        assert!(matches!(a.author, Author::Human(_)));
        assert!(matches!(a.basis, Basis::Statement(k) if *k == key(12)));
    }
    assert_eq!(group[2].subject, group[0].object);
    assert_eq!(
        group[2].object,
        &Endpoint {
            record: key(4),
            role: Role::System
        }
    );
}

#[test]
fn correction_retains_inference_competitor_and_explicit_replacement() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let checked = context.validate(DOCUMENT, View::Current).unwrap();
    let owners: Vec<_> = checked
        .assertions()
        .filter(|a| a.relation == Relation::Owns)
        .collect();
    let [original, alternative, correction, retired] = owners.as_slice() else {
        panic!("owner history")
    };
    assert_eq!(original.confidence, Confidence::Low);
    assert!(
        matches!(original.basis, Basis::Inference{rule, from, to} if rule == "c/sibling-include/v1" && from.evidence == key(10) && to.evidence == key(11))
    );
    assert_eq!(original.portable["lifecycle"], "proposed");
    assert_eq!(
        alternative.challenge,
        Some(&Challenge::CompetesWith(key(23)))
    );
    assert!(matches!(alternative.author, Author::Agent(_)));
    assert_eq!(correction.challenge, Some(&Challenge::Corrects(key(23))));
    assert_eq!(correction.portable["adoption"]["reference"], json!(key(12)));
    assert_eq!(retired.record.id, original.record.id);
    assert_eq!(retired.record.revision, 2);
    assert_eq!(retired.portable["superseded_by"], json!(key(25)));
    assert!(retired.basis == original.basis);
}

#[test]
fn observation_is_distinct_from_inference_interface_and_authority() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let checked = context.validate(DOCUMENT, View::Current).unwrap();
    let find = |relation| {
        checked
            .assertions()
            .find(|a| a.relation == relation)
            .unwrap()
    };
    let observed = find(Relation::ObservedFlow);
    let inferred = find(Relation::Flow);
    assert_eq!(observed.subject, inferred.subject);
    assert_eq!(observed.object, inferred.object);
    assert!(matches!(observed.basis, Basis::Observation(k) if *k == key(13)));
    assert!(matches!(inferred.basis, Basis::Inference { .. }));
    assert_eq!(
        find(Relation::Exposes).object,
        &Endpoint {
            record: key(6),
            role: Role::Interface
        }
    );
    let authority = find(Relation::Decides);
    assert_eq!(
        authority.object,
        &Endpoint {
            record: key(7),
            role: Role::Decision
        }
    );
    assert_eq!(authority.portable["lifecycle"], "proposed");
}

#[test]
fn domain_counterexamples_fail_on_the_same_valid_records() {
    let fixture = Fixture::new();
    let cases: Vec<Value> = serde_json::from_str(include_str!("../fixtures/invalid.json")).unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let mut data = document();
        *data.pointer_mut(case["path"].as_str().unwrap()).unwrap() = case["value"].clone();
        let encoded = serde_json::to_vec(&data).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&encoded).unwrap(), data);
        assert_eq!(
            fixture.error(&encoded).to_string(),
            case["error"],
            "{}",
            case["name"]
        );
    }
}

#[test]
fn replay_collapses_but_divergent_revisions_never_win_in_either_order() {
    let fixture = Fixture::new();
    let context = fixture.context();
    for (section, field, change) in [
        ("assertions", "confidence", "low"),
        ("endpoints", "role", "system"),
    ] {
        let mut data = document();
        let mut copy = data[section][0].clone();
        data[section].as_array_mut().unwrap().push(copy.clone());
        let replay = context
            .validate(&serde_json::to_vec(&data).unwrap(), View::Current)
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&replay.to_json().unwrap()).unwrap(),
            document()
        );
        copy[field] = json!(change);
        data[section].as_array_mut().unwrap().push(copy);
        for _ in 0..2 {
            assert_eq!(
                fixture.error(&serde_json::to_vec(&data).unwrap()),
                Error::AmbiguousIdentity
            );
            data[section].as_array_mut().unwrap().reverse();
        }
    }
}

#[test]
fn opaque_reference_cannot_recover_missing_bytes() {
    let mut records: Value = serde_json::from_slice(RECORDS).unwrap();
    let record = records
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == key(12).id)
        .unwrap();
    record["sources"] = json!([{"reference":"file:///PRIVATE","content_id":record["content_id"]}]);
    let mut fixture = Fixture::with_records(&serde_json::to_vec(&records).unwrap());
    fixture.inputs.retain(|i| i.evidence != key(12));
    assert_eq!(fixture.error(DOCUMENT), Error::Unavailable);
}

#[test]
fn observation_must_be_independently_bound_to_this_revision() {
    let mut fixture = Fixture::new();
    fixture.inputs[3].kind = InputKind::Observation {
        assertion: Reference {
            revision: 2,
            ..key(28)
        },
    };
    assert_eq!(fixture.error(DOCUMENT), Error::MissingObservation);
    fixture.inputs[3].kind = InputKind::Statement;
    assert_eq!(fixture.error(DOCUMENT), Error::MissingObservation);
}

#[test]
fn unknown_verification_cannot_support_observation() {
    let mut records: Value = serde_json::from_slice(RECORDS).unwrap();
    records
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == key(13).id)
        .unwrap()["verification"] = json!("unknown");
    assert_eq!(
        Fixture::with_records(&serde_json::to_vec(&records).unwrap()).error(DOCUMENT),
        Error::MissingObservation
    );
}

#[test]
fn exact_record_resolution_does_not_imply_predicate_compatibility() {
    let mut records: Value = serde_json::from_slice(RECORDS).unwrap();
    records
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == key(29).id)
        .unwrap()["predicate"] = json!("contradicts");
    assert_eq!(
        Fixture::with_records(&serde_json::to_vec(&records).unwrap()).error(DOCUMENT),
        Error::UnsupportedProjection
    );
}

#[test]
fn evidence_byte_and_role_substitution_fails_closed() {
    let mut fixture = Fixture::new();
    fixture.inputs[0].bytes = b"PRIVATE";
    assert_eq!(fixture.error(DOCUMENT), Error::DigestMismatch);
    fixture.inputs[0].bytes = MAIN;
    fixture.inputs[0].kind = InputKind::Source {
        path: "south/main.c",
    };
    assert_eq!(fixture.error(DOCUMENT), Error::DanglingAnchor);
    fixture.inputs[0].evidence = key(11);
    assert_eq!(fixture.error(DOCUMENT), Error::AmbiguousIdentity);
}

#[test]
fn changed_source_preserves_historical_inspection_only() {
    let mut fixture = Fixture::new();
    fs::write(fixture.root.path().join("north/main.c"), "changed").unwrap();
    let later = capture(&mut fixture.project);
    assert_eq!(fixture.error(DOCUMENT), Error::Stale);
    let context = fixture.context();
    let history = context.validate(DOCUMENT, View::Historical).unwrap();
    assert_eq!(history.view(), View::Historical);
    assert_eq!(
        serde_json::from_slice::<Value>(&history.to_json().unwrap()).unwrap(),
        document()
    );
    let later_context = Context {
        report: &later,
        ..context
    };
    assert_eq!(
        later_context.validate(DOCUMENT, View::Historical).err(),
        Some(Error::WrongRevision)
    );
}

#[test]
fn event_loss_fences_encoding_and_a_rescan_cannot_reuse_the_generation() {
    let mut fixture = Fixture::new();
    let context = fixture.context();
    let checked = context.validate(DOCUMENT, View::Current).unwrap();
    fixture.project.invalidator().unwrap().invalidate();
    assert_eq!(checked.to_json(), Err(Error::UnknownFreshness));
    assert_eq!(fixture.error(DOCUMENT), Error::UnknownFreshness);
    fixture.report = capture(&mut fixture.project);
    assert_eq!(fixture.error(DOCUMENT), Error::WrongRevision);
}

#[test]
fn stale_or_unknown_external_evidence_blocks_only_current_inspection() {
    let mut fixture = Fixture::new();
    for (freshness, reason) in [
        (Freshness::Stale, Error::Stale),
        (Freshness::Unknown, Error::UnknownFreshness),
    ] {
        fixture.inputs[3].freshness = freshness;
        assert_eq!(fixture.error(DOCUMENT), reason);
        assert!(
            fixture
                .context()
                .validate(DOCUMENT, View::Historical)
                .is_ok()
        );
    }
}

#[test]
fn excessive_depth_size_and_cardinality_are_rejected_without_echoing_content() {
    let fixture = Fixture::new();
    assert_eq!(fixture.error(&vec![b' '; (1 << 20) + 1]), Error::Limit);
    let mut data = document();
    data["assertions"] = json!(vec![&data["assertions"][0]; 257]);
    assert_eq!(
        fixture.error(&serde_json::to_vec(&data).unwrap()),
        Error::Limit
    );
    let text = str::from_utf8(DOCUMENT).unwrap();
    for malformed in [
        text.replacen('{', r#"{"PRIVATE":true,"#, 1),
        text.replacen('{', r#"{"version":1,"#, 1),
        format!(r#"{{"assertions":{}"#, "[".repeat(30000)),
    ] {
        assert_eq!(fixture.error(malformed.as_bytes()).to_string(), "Malformed");
    }
}

#[test]
fn independent_documents_cannot_reinterpret_one_portable_revision() {
    let fixture = Fixture::new();
    for (field, value) in [
        ("confidence", json!("medium")),
        ("author", json!({"human": key(93).id})),
        ("basis", json!({"statement": key(16)})),
    ] {
        let mut data = document();
        data["assertions"][0][field] = value;
        assert_eq!(
            fixture.error(&serde_json::to_vec(&data).unwrap()),
            Error::AmbiguousIdentity
        );
    }
}

#[test]
fn a_later_redaction_blocks_current_use_of_older_available_evidence() {
    let mut records: Value = serde_json::from_slice(RECORDS).unwrap();
    let mut redaction = records
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == key(14).id)
        .unwrap()
        .clone();
    redaction["id"] = json!(key(13).id);
    redaction["revision"] = json!(2);
    records.as_array_mut().unwrap().push(redaction);
    let fixture = Fixture::with_records(&serde_json::to_vec(&records).unwrap());
    assert_eq!(fixture.error(DOCUMENT), Error::Stale);
    assert!(
        fixture
            .context()
            .validate(DOCUMENT, View::Historical)
            .is_ok()
    );
}

#[test]
fn wrong_snapshot_or_unobserved_report_fails_even_for_history() {
    let mut fixture = Fixture::new();
    let other = Fixture::with_records(include_bytes!(
        "../../../tools/mythic-inspect/examples/partial.json"
    ));
    let context = Context {
        records: &other.records,
        ..fixture.context()
    };
    assert_eq!(
        context.validate(DOCUMENT, View::Historical).err(),
        Some(Error::WrongRevision)
    );
    let mut local =
        Project::open(&fixture.root.path().canonicalize().unwrap(), Metadata::Skip).unwrap();
    fixture.report = capture(&mut local);
    assert_eq!(
        fixture.context().validate(DOCUMENT, View::Historical).err(),
        Some(Error::UnknownFreshness)
    );
}

#[test]
fn dangling_replacement_is_unknown_even_if_the_v0_export_is_valid() {
    let fixture = Fixture::new();
    let mut data = document();
    data["assertions"].as_array_mut().unwrap().remove(5);
    assert_eq!(
        fixture.error(&serde_json::to_vec(&data).unwrap()),
        Error::UnknownReference
    );
}

#[test]
fn positional_arrays_cannot_replace_reference_objects() {
    let fixture = Fixture::new();
    let mut data = document();
    data["assertions"][0]["record"] = json!([key(20).id, 1]);
    assert_eq!(
        fixture.error(&serde_json::to_vec(&data).unwrap()),
        Error::Malformed
    );
}

#[test]
fn evidence_budget_counts_every_binding_and_empty_observations_are_unavailable() {
    let mut fixture = Fixture::new();
    fixture.inputs[3].bytes = &[];
    assert_eq!(fixture.error(DOCUMENT), Error::Unavailable);
    let large = vec![0_u8; (1 << 20) + 1];
    let mut inputs = vec![Input {
        evidence: key(30),
        kind: InputKind::Statement,
        bytes: &large,
        freshness: Freshness::Current,
    }];
    let check = |inputs: &[Input<'_>]| {
        Context {
            inputs,
            ..fixture.context()
        }
        .validate(DOCUMENT, View::Current)
        .err()
    };
    assert_eq!(check(&inputs), Some(Error::Limit));
    inputs.clear();
    for n in 30..39 {
        inputs.push(Input {
            evidence: key(n),
            kind: InputKind::Statement,
            bytes: &large[..1 << 20],
            freshness: Freshness::Current,
        });
    }
    assert_eq!(check(&inputs), Some(Error::Limit));
}

#[test]
fn producer_can_rebuild_source_digests_from_unordered_objects() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let checked = context.validate(DOCUMENT, View::Current).unwrap();
    let doc = document();
    for (raw, a) in doc["assertions"]
        .as_array()
        .unwrap()
        .iter()
        .zip(checked.assertions())
    {
        let digest = annotation_content_id(
            &serde_json::to_vec(raw).unwrap(),
            a.subject.role,
            a.object.role,
        )
        .unwrap();
        assert_eq!(a.portable["sources"][0]["content_id"], digest);
    }
}

#[test]
fn an_include_cannot_establish_decision_authority() {
    let mut data = document();
    data["assertions"][10]["basis"] = data["assertions"][8]["basis"].clone();
    let mut records: Value = serde_json::from_slice(RECORDS).unwrap();
    records
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == key(29).id)
        .unwrap()["classification"] = json!("inferred");
    let fixture = Fixture::with_records(&serde_json::to_vec(&records).unwrap());
    assert_eq!(
        fixture.error(&serde_json::to_vec(&data).unwrap()),
        Error::InvalidDerivation
    );
}
