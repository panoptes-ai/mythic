// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Decode a bounded record batch before serde_json can collapse duplicate
//! members or round revisions. Adapted from FMT-04 (tree 82c1c65), which exposes only a CLI.

use crate::Error::{self, Rejected};
use serde::de::{Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Value, value::RawValue};
use std::fmt;

const LIMIT: usize = 256;

pub fn batch(bytes: &[u8]) -> Result<Vec<Value>, Error> {
    let raw = serde_json::from_slice(bytes).map_err(|_| Rejected("invalid_json"))?;
    match decode(raw, 0)? {
        Value::Array(items) if !items.is_empty() => Ok(items),
        _ => Err(Rejected("expected_nonempty_array")),
    }
}

fn decode(raw: &RawValue, depth: usize) -> Result<Value, Error> {
    let text = raw.get();
    let invalid = Rejected("invalid_json");
    match text.as_bytes().first() {
        Some(b'{' | b'[') if depth >= 12 => Err(Rejected("too_deep")),
        Some(b'{' | b'[') => serde_json::Deserializer::from_str(text)
            .deserialize_any(Container(depth + 1))
            .map_err(|_| invalid)?,
        Some(b'-' | b'0'..=b'9') => integer(text)
            .map(Value::from)
            .ok_or(Rejected("invalid_number")),
        _ => serde_json::from_str(text).map_err(|_| invalid),
    }
}

struct Container(usize);

impl<'de> Visitor<'de> for Container {
    type Value = Result<Value, Error>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("an object or array")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        // Consume the enclosing container even on refusal. Returning early
        // makes serde report trailing data instead of the nested error.
        let mut result = Ok(serde_json::Map::new());
        while let Some((name, raw)) = map.next_entry::<String, &RawValue>()? {
            result = result.and_then(|mut fields| {
                if fields.len() == LIMIT {
                    return Err(Rejected("too_many_items"));
                }
                if fields.contains_key(&name) {
                    return Err(Rejected("duplicate_key"));
                }
                fields.insert(name, decode(raw, self.0)?);
                Ok(fields)
            });
        }
        Ok(result.map(Value::Object))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut result = Ok(Vec::new());
        while let Some(raw) = seq.next_element::<&RawValue>()? {
            result = result.and_then(|mut items| {
                if items.len() == LIMIT {
                    return Err(Rejected("too_many_items"));
                }
                items.push(decode(raw, self.0)?);
                Ok(items)
            });
        }
        Ok(result.map(Value::Array))
    }
}

// All v0 numbers are integers. Shift the decimal point only if every
// discarded digit is zero. Never expand an input-controlled exponent.
fn integer(s: &str) -> Option<i64> {
    let (base, exponent) = s.split_once(['e', 'E']).unwrap_or((s, "0"));
    let places = base
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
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
        .parse::<i64>()
        .ok()?
        .checked_mul(10i64.checked_pow(shift.try_into().ok()?)?)
}
