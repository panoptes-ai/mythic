// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

use jsonschema::Validator;
use serde_json::{Value, json};
use std::process::ExitCode;

const CASES: &[u8] = include_bytes!("../../../fixtures/mythic-execution/v0/traces.json");
const REQUIRED: &[&str] = &[
    "completed",
    "disconnect",
    "recovered",
    "omitted",
    "widened-offer",
    "widened-request",
    "stale-evidence",
    "unresolved-authority",
    "revoked",
    "cancelled",
    "future",
    "malformed",
    "best-effort",
];
const AUTHORITY: &str = "urn:uuid:00000000-0000-4000-8000-000000000002";

fn schema(bytes: &[u8]) -> Result<Validator, &'static str> {
    let value = serde_json::from_slice(bytes).map_err(|_| "invalid schema JSON")?;
    jsonschema::validator_for(&value).map_err(|_| "invalid schema")
}

fn outcome(reason: &str, effects: u8, detail: Option<&Value>) -> Value {
    json!({"reason":reason,"effects":effects,"detail":detail})
}

fn simulate(
    case: &Value,
    request_schema: &Validator,
    offer_schema: &Validator,
) -> Result<Value, &'static str> {
    let request = &case["request"];
    let offer = &case["offer"];
    let steps = case["steps"]
        .as_array()
        .filter(|s| s.len() <= 64)
        .ok_or("invalid steps")?;
    if !steps.iter().all(|s| {
        matches!(
            s.as_str(),
            Some("disconnect" | "recover" | "effect" | "cancel" | "revoke")
        ) || s
            .as_object()
            .is_some_and(|o| o.len() == 1 && o.contains_key("evidence"))
    }) {
        return Err("unknown step");
    }
    for (message, schema) in [(request, request_schema), (offer, offer_schema)] {
        if message["version"].as_u64().is_some_and(|v| v != 0) {
            return Ok(outcome("unsupported-version", 0, None));
        }
        if !schema.is_valid(message) {
            return Ok(outcome("malformed", 0, None));
        }
    }
    let authority = &request["authority"];
    if authority["id"] != AUTHORITY
        || authority["revision"].as_f64() != Some(1.0)
        || request["effect"] != "observe"
        || offer["effect"] != request["effect"]
    {
        return Ok(outcome("denied", 0, None));
    }
    let guaranteed = offer["guaranteed"].as_array().ok_or("invalid offer")?;
    for cap in request["required"].as_array().ok_or("invalid request")? {
        if !guaranteed.contains(cap) {
            return Ok(outcome("unsupported", 0, Some(cap)));
        }
    }
    let mut connected = true;
    let mut observed = false;
    let mut reason = "unknown";
    for step in steps {
        match step.as_str() {
            Some("disconnect") => connected = false,
            Some("recover") => connected = true,
            Some("effect") if connected => observed = true,
            None if connected
                && observed
                && step["evidence"]["id"] == request["evidence"]["id"]
                && step["evidence"]["revision"].as_f64()
                    == request["evidence"]["revision"].as_f64()
                && step["evidence"].as_object().is_some_and(|r| r.len() == 2) =>
            {
                reason = "completed";
                break;
            }
            Some("cancel") => {
                reason = "cancelled";
                break;
            }
            Some("revoke") => {
                reason = "revoked";
                break;
            }
            _ => {}
        }
    }
    Ok(outcome(reason, u8::from(observed), None))
}

fn check(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.len() > 65536 {
        return Err("suite exceeds byte limit");
    }
    let cases: Value = serde_json::from_slice(bytes).map_err(|_| "invalid suite JSON")?;
    let cases = cases.as_object().ok_or("expected named cases")?;
    if cases.len() != REQUIRED.len() {
        return Err("unexpected fixture count");
    }
    let request = schema(include_bytes!(
        "../../../docs/spec/mythic-execution/v0/schema/request.json"
    ))?;
    let offer = schema(include_bytes!(
        "../../../docs/spec/mythic-execution/v0/schema/offer.json"
    ))?;
    for &name in REQUIRED {
        let case = cases.get(name).ok_or("missing fixture")?;
        if ["request", "offer", "steps", "expected"]
            .iter()
            .any(|field| case.get(field).is_none())
        {
            return Err("missing fixture field");
        }
        if simulate(case, &request, &offer)? != case["expected"] {
            return Err(name);
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match check(CASES) {
        Ok(()) => {
            println!("{} conformance cases passed", REQUIRED.len());
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("Fixture check failed: {reason}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_or_missing_expectations_fail() {
        let mut cases: Value = serde_json::from_slice(CASES).unwrap();
        for wrong in [
            json!(null),
            outcome("completed", 1, None),
            outcome("unsupported", 0, None),
        ] {
            cases["omitted"]["expected"] = wrong;
            assert!(check(&serde_json::to_vec(&cases).unwrap()).is_err());
        }
        cases.as_object_mut().unwrap().remove("disconnect");
        assert!(check(&serde_json::to_vec(&cases).unwrap()).is_err());
    }
}
