// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Extract only the replay key. RUN-01 owns complete wire validation.

use mythic_audit::{Id, Reference};
use mythic_runtime::Error;
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
struct Header<'a> {
    #[serde(borrow)]
    operation: &'a RawValue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Operation<'a> {
    id: Id,
    #[serde(borrow)]
    revision: &'a RawValue,
}

pub(super) fn operation(request: &[u8], offer: &[u8]) -> Result<Reference, Error> {
    if request.len().saturating_add(offer.len()) > 65_536
        || request.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{')
    {
        return Err(Error::Malformed);
    }
    let Header { operation } = serde_json::from_slice(request).map_err(|_| Error::Malformed)?;
    // Serde also accepts positional arrays for structs. They cannot claim
    // an operation identity in the named-object v0 wire format.
    if !operation.get().starts_with('{') {
        return Err(Error::Malformed);
    }
    let operation: Operation<'_> =
        serde_json::from_str(operation.get()).map_err(|_| Error::Malformed)?;
    let revision = revision(operation.revision.get()).ok_or(Error::Malformed)?;
    Ok(Reference {
        id: operation.id,
        revision,
    })
}

// Match RUN-01's exact decimal integers. A float conversion could alias a
// non-integer to a valid operation and consume its replay key before dispatch.
fn revision(raw: &str) -> Option<u32> {
    let (base, exponent) = raw.split_once(['e', 'E']).unwrap_or((raw, "0"));
    let places = base.split_once('.').map_or(0, |(_, part)| part.len());
    let digits = base.replace('.', "");
    let significant = digits.trim_end_matches('0');
    let shift = exponent
        .parse::<i32>()
        .ok()?
        .checked_sub(i32::try_from(places).ok()?)?
        .checked_add(i32::try_from(digits.len() - significant.len()).ok()?)?;
    let value = significant
        .parse::<u32>()
        .ok()?
        .checked_mul(10u32.checked_pow(shift.try_into().ok()?)?)?;
    (1..=2_147_483_647).contains(&value).then_some(value)
}
