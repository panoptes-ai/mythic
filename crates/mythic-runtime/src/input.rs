// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Strict v0 wire boundary. Keep opaque instructions out of the runtime.

use crate::Error::{self, Malformed, UnsupportedVersion};
use mythic_audit::{Id, Reference};
use mythic_enforcement::{self as sec, Effect};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: Integer,
    operation: Link,
    authority: Link,
    evidence: Link,
    // Validate the optional link. Compensation requires its own fresh grant.
    #[serde(default, rename = "compensates", deserialize_with = "present")]
    _compensates: Option<Link>,
    objective: String,
    instruction: String,
    #[serde(default, deserialize_with = "present")]
    delegated_choice: Option<String>,
    constraints: Vec<String>,
    expected_result: String,
    required: Vec<String>,
    effect: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Offer {
    version: Integer,
    guaranteed: Vec<String>,
    effect: String,
}

// Optional fields may be absent, but explicit null is never valid.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

// Serde structs also accept positional arrays. Only named objects are v0.
fn object<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, Error> {
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Malformed);
    }
    serde_json::from_slice(bytes).map_err(|_| Malformed)
}

struct Integer(u32);

impl<'de> Deserialize<'de> for Integer {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = <&RawValue>::deserialize(d)?;
        integer(raw.get())
            .map(Self)
            .ok_or_else(|| serde::de::Error::custom("invalid integer"))
    }
}

// As in mythic-inspect, accept exact decimal integers without rounding a
// near miss into a valid revision or expanding an untrusted exponent.
fn integer(s: &str) -> Option<u32> {
    let (base, exponent) = s.split_once(['e', 'E']).unwrap_or((s, "0"));
    let places = base.split_once('.').map_or(0, |(_, part)| part.len());
    let digits = base.replace('.', "");
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() || significant == "-" {
        return Some(0);
    }
    let shift = exponent
        .parse::<i32>()
        .ok()?
        .checked_sub(i32::try_from(places).ok()?)?
        .checked_add(i32::try_from(digits.len() - significant.len()).ok()?)?;
    significant
        .parse::<u32>()
        .ok()?
        .checked_mul(10u32.checked_pow(shift.try_into().ok()?)?)
}

pub(crate) struct Link {
    pub audit: Reference,
    enforcement: sec::Reference,
}

impl<'de> Deserialize<'de> for Link {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            id: String,
            revision: Integer,
        }

        let raw = <&RawValue>::deserialize(d)?;
        let invalid = || serde::de::Error::custom("invalid reference");
        let Wire {
            id,
            revision: Integer(revision),
        } = object(raw.get().as_bytes()).map_err(|_| invalid())?;
        if !(1..=2_147_483_647).contains(&revision) {
            return Err(invalid());
        }
        Ok(Self {
            audit: Reference {
                id: Id::try_from(id.as_str()).map_err(|_| invalid())?,
                revision,
            },
            enforcement: sec::Reference {
                id: Uuid::try_parse(&id).map_err(|_| invalid())?.as_u128(),
                revision,
            },
        })
    }
}

fn text(value: &str) -> bool {
    (1..=1024).contains(&value.chars().count())
}

fn name(value: &str) -> bool {
    value.len() <= 32
        && value.starts_with(|c: char| c.is_ascii_lowercase())
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn list(values: &[String], valid: fn(&str) -> bool) -> bool {
    values.len() <= 16
        && values
            .iter()
            .enumerate()
            .all(|(i, item)| valid(item) && !values[..i].contains(item))
}

fn effect(value: &str) -> Result<Effect, Error> {
    match value {
        "observe" => Ok(Effect::Observe),
        "modify" => Ok(Effect::Modify),
        _ => Err(Malformed),
    }
}

pub(crate) struct Validated {
    pub operation: Link,
    pub authority: Link,
    pub evidence: Reference,
    pub required: Vec<String>,
    pub fingerprint: [[u8; 32]; 2],
    guaranteed: Vec<String>,
    requested: Effect,
    offered: Effect,
}

impl Validated {
    pub fn parse(request: &[u8], offer: &[u8]) -> Result<Self, Error> {
        if request.len().saturating_add(offer.len()) > 65_536 {
            return Err(Malformed);
        }
        let req: Request = object(request)?;
        if req.version.0 != 0 {
            return Err(UnsupportedVersion);
        }
        if !text(&req.objective)
            || !text(&req.instruction)
            || !text(&req.expected_result)
            || !req.delegated_choice.as_deref().is_none_or(text)
            || !list(&req.constraints, text)
            || !list(&req.required, name)
        {
            return Err(Malformed);
        }
        let requested = effect(&req.effect)?;
        let reply: Offer = object(offer)?;
        if reply.version.0 != 0 {
            return Err(UnsupportedVersion);
        }
        if !list(&reply.guaranteed, name) {
            return Err(Malformed);
        }
        Ok(Self {
            operation: req.operation,
            authority: req.authority,
            evidence: req.evidence.audit,
            requested,
            offered: effect(&reply.effect)?,
            required: req.required,
            guaranteed: reply.guaranteed,
            fingerprint: [Sha256::digest(request).into(), Sha256::digest(offer).into()],
        })
    }

    pub fn check(&self, policy: &sec::Policy) -> sec::Decision {
        let required: Vec<_> = self.required.iter().map(String::as_str).collect();
        let guaranteed: Vec<_> = self.guaranteed.iter().map(String::as_str).collect();
        let exchange = sec::Exchange {
            operation: self.operation.enforcement,
            authority: self.authority.enforcement,
            requested: self.requested,
            offered: self.offered,
            required: &required,
            guaranteed: &guaranteed,
        };
        sec::preview(
            exchange,
            policy,
            sec::Scope::READ,
            "supplied-graph",
            sec::Mode::Simulation,
        )
    }
}
