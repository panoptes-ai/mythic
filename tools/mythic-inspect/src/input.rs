// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Read one bounded document. Keep raw member values until keys are unique
//! and numbers can be decoded without a floating-point round trip.

use crate::report::Finding;
use rustix::fs::{self, Mode, OFlags};
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::{Value, json, value::RawValue};
use std::{
    collections::BTreeMap,
    fmt,
    fs::File,
    io::{self, Read},
    path::Path,
};

const MAX_BYTES: u64 = 1 << 20;
const MAX_DEPTH: usize = 12;
const MAX_ITEMS: usize = 256;

fn open(path: &Path) -> io::Result<File> {
    // Resolve the entire path without symlinks and check the opened handle.
    // NONBLOCK prevents a FIFO from waiting for a writer before metadata().
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK;
    #[cfg(target_os = "macos")]
    let fd = fs::open(path, flags | OFlags::NOFOLLOW_ANY, Mode::empty())?;
    #[cfg(target_os = "linux")]
    let fd = fs::openat2(
        fs::CWD,
        path,
        flags,
        Mode::empty(),
        fs::ResolveFlags::NO_SYMLINKS,
    )?;
    let file = File::from(fd);
    if !file.metadata()?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(file)
}

pub fn read(path: &Path) -> Result<Value, Finding> {
    let mut bytes = Vec::new();
    let source: Box<dyn Read> = if path.as_os_str() == "-" {
        Box::new(io::stdin().lock())
    } else {
        Box::new(open(path).map_err(|_| "input_error")?)
    };
    source
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "input_error")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("input_too_large".into());
    }
    let raw = serde_json::from_slice(&bytes).map_err(|error| {
        Finding::new(
            "invalid_json",
            "",
            json!({"line": error.line(), "column": error.column()}),
        )
    })?;
    decode(raw, 0).map_err(Finding::from)
}

// A normal map deserializer would silently overwrite earlier values.
struct Members;

impl<'de> Visitor<'de> for Members {
    type Value = Result<BTreeMap<String, &'de RawValue>, &'static str>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entries = BTreeMap::new();
        let mut status = Ok(());
        while let Some((key, raw)) = map.next_entry()? {
            if entries.len() == MAX_ITEMS {
                status = Err("too_many_items");
            } else if entries.insert(key, raw).is_some() {
                status = Err("duplicate_key");
            }
        }
        Ok(status.map(|()| entries))
    }
}

fn decode(raw: &RawValue, depth: usize) -> Result<Value, &'static str> {
    let s = raw.get();
    if depth >= MAX_DEPTH && s.starts_with(['{', '[']) {
        return Err("too_deep");
    }
    match s.chars().next() {
        Some('{') => {
            let members = serde_json::Deserializer::from_str(s)
                .deserialize_map(Members)
                .map_err(|_| "invalid_json")??;
            members
                .into_iter()
                .map(|(key, value)| Ok((key, decode(value, depth + 1)?)))
                .collect::<Result<_, _>>()
                .map(Value::Object)
        }
        Some('[') => {
            let values: Vec<&RawValue> = serde_json::from_str(s).map_err(|_| "invalid_json")?;
            if values.len() > MAX_ITEMS {
                return Err("too_many_items");
            }
            values
                .into_iter()
                .map(|v| decode(v, depth + 1))
                .collect::<Result<_, _>>()
                .map(Value::Array)
        }
        Some('-' | '0'..='9') => integer(s).map(Value::from).ok_or("invalid_number"),
        _ => serde_json::from_str(s).map_err(|_| "invalid_json"),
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
