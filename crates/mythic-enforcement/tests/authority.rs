// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Exercise the accepted synthetic inputs as data. No fixture launches a command.

use mythic_enforcement::{
    Adoption, Class, Denial, Effect, Exchange, Mode, Outcome, Permission, Policy, Reference, Scope,
    preview,
};
use serde_json::Value;

fn reference(value: &Value) -> Reference {
    let uuid = value["id"]
        .as_str()
        .unwrap()
        .strip_prefix("urn:uuid:")
        .unwrap();
    Reference {
        id: u128::from_str_radix(&uuid.replace('-', ""), 16).unwrap(),
        revision: value["revision"].as_u64().unwrap().try_into().unwrap(),
    }
}

fn effect(value: &Value) -> Effect {
    match value["effect"].as_str().unwrap() {
        "observe" => Effect::Observe,
        "modify" => Effect::Modify,
        _ => panic!("unknown effect"),
    }
}

fn names(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

fn scope(value: &Value) -> Option<Scope> {
    if value.is_null() {
        return None;
    }
    let permissions: Vec<_> = names(value)
        .into_iter()
        .map(|name| match name {
            "read-graph" => Permission::ReadGraph,
            "replace-graph" => Permission::ReplaceGraph,
            "run-analyzer" => Permission::RunAnalyzer,
            "send-graph" => Permission::SendGraph,
            "use-signer" => Permission::UseSigner,
            "publish-report" => Permission::PublishReport,
            _ => panic!("unknown permission"),
        })
        .collect();
    Scope::from_permissions(&permissions)
}

fn compare(name: &str, input: &Value, grant: &Value, traces: &Value, expected: &Value) {
    let trace = &traces[input["trace"].as_str().unwrap()];
    let request = &trace["request"];
    let offer = &trace["offer"];
    let required = names(&request["required"]);
    let exchange = Exchange {
        operation: reference(&request["operation"]),
        authority: reference(&request["authority"]),
        requested: effect(request),
        offered: effect(offer),
        required: &required,
        guaranteed: &names(&offer["guaranteed"]),
    };
    let policy = Policy {
        revision: 1,
        adoption: match input["adoption"].as_str().unwrap() {
            "current" => Adoption::Current {
                authority: reference(&grant["authority"]),
                effect: effect(grant),
                scope: scope(&grant["permissions"]).unwrap(),
            },
            "revoked" => Adoption::Revoked,
            "superseded" => Adoption::Unresolved,
            _ => panic!("unknown adoption"),
        },
        user: scope(&input["user"]),
        project: scope(&input["project"]),
        task: scope(&input["task"]),
    };
    let mode = match input["mode"].as_str().unwrap() {
        "simulation" => Mode::Simulation,
        "instruction" => Mode::Instruction,
        "native" => Mode::Native,
        _ => panic!("unknown mode"),
    };
    let result = preview(
        exchange,
        &policy,
        scope(&input["needs"]).unwrap(),
        input["target"].as_str().unwrap(),
        mode,
    );

    let class = match result.class() {
        Class::Simulated => "simulated",
        Class::Unproven => "unproven",
        Class::Advisory => "advisory",
        Class::Enforced => panic!("fixture must not authorize real effects"),
    };
    use Denial::*;
    use Outcome::*;
    let (status, reason) = match result.outcome {
        Allowed => ("allowed", "satisfied"),
        Denied(denial) => (
            "denied",
            match denial {
                InvalidInput => "invalid-input",
                Revoked => "revoked",
                UnresolvedAuthority => "unresolved-authority",
                UnsafeTarget => "unsafe-target",
                OutsideGrant => "outside-grant",
                OutsideUser => "outside-user",
                OutsideProject => "outside-project",
                OutsideTask => "outside-task",
                EffectMismatch => "effect-mismatch",
                Stale => panic!("unexpected stale exchange"),
            },
        ),
        MissingGuarantee(index) => {
            assert_eq!(required[index], expected["detail"]);
            ("unsupported", "missing-guarantee")
        }
        InsufficientEnforcement => ("unsupported", "insufficient-enforcement"),
        Unknown => panic!("no dispatch"),
    };
    assert_eq!(expected["class"], class, "{name}");
    assert_eq!(expected["result"], status, "{name}");
    assert_eq!(expected["reason"], reason, "{name}");
    assert_eq!(scope(&expected["scope"]), Some(result.scope), "{name}");
    assert_eq!(
        expected["revision"].as_u64(),
        result.resolved.map(|r| u64::from(r.revision)),
        "{name}"
    );
}

#[test]
fn all_v0_previews_and_effect_rechecks_match() {
    let suite: Value = serde_json::from_str(include_str!(
        "../../../fixtures/mythic-authority/v0/cases.json"
    ))
    .unwrap();
    let traces: Value = serde_json::from_str(include_str!(
        "../../../fixtures/mythic-execution/v0/traces.json"
    ))
    .unwrap();
    assert_eq!(suite["version"], 0);
    let mut count = 0;
    for (name, case) in suite["cases"].as_object().unwrap() {
        let mut input = suite["defaults"].clone();
        for (overrides, expected) in [
            ("input", "expected"),
            ("before_effect", "expected_at_effect"),
        ] {
            if let Some(fields) = case[overrides].as_object() {
                input.as_object_mut().unwrap().extend(fields.clone());
                compare(name, &input, &suite["grant"], &traces, &case[expected]);
                count += 1;
            }
        }
    }
    assert_eq!(count, 24);
}

#[test]
fn duplicate_permissions_are_invalid() {
    assert_eq!(Scope::from_permissions(&[Permission::RunAnalyzer; 2]), None);
}

#[test]
fn unknown_guarantees_never_authorize_simulation() {
    let authority = Reference {
        id: 0x4000_8000_0000_0000_0002,
        revision: 1,
    };
    let policy = Policy {
        revision: 1,
        adoption: Adoption::Current {
            authority,
            effect: Effect::Observe,
            scope: Scope::READ,
        },
        user: Some(Scope::READ),
        project: Some(Scope::READ),
        task: Some(Scope::READ),
    };
    let exchange = Exchange {
        operation: Reference {
            id: 0x4000_8000_0000_0000_0001,
            revision: 1,
        },
        authority,
        requested: Effect::Observe,
        offered: Effect::Observe,
        required: &["offline", "unverified"],
        guaranteed: &["offline", "unverified"],
    };
    let check = |input| {
        preview(
            input,
            &policy,
            Scope::READ,
            "supplied-graph",
            Mode::Simulation,
        )
    };
    assert_eq!(check(exchange).outcome, Outcome::InsufficientEnforcement);
    assert_eq!(
        check(Exchange {
            guaranteed: &["offline"],
            ..exchange
        })
        .outcome,
        Outcome::MissingGuarantee(1)
    );
    assert_eq!(
        check(Exchange {
            required: &["offline"; 2],
            ..exchange
        })
        .outcome,
        Outcome::Denied(Denial::InvalidInput)
    );
}
