// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Append-only, checkout-local storage for portable v0 record arrays.
//!
//! Only the trusted host selects a root and approves publication. Git, source
//! lookup, credential access and external evidence retrieval stay outside.

mod decode;
mod storage;

use jsonschema::Validator;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fmt, path::Path};

const SCHEMA: &str = include_str!("../../../docs/spec/mythic-format/v0/schema/record.json");
const MAX_BYTES: usize = 1 << 20;
const MAX_RECORDS: usize = 256;

/// Failures carry no paths, input values or raw system diagnostics.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Rejected(&'static str),
    Limit,
    UnsupportedVersion,
    Conflict,
    Denied,
    Stale,
    /// Another publisher owns the stage or left it after an interruption.
    Pending,
    UnsafeLayout,
    Io,
    /// Publication crossed the rename boundary. Reopen before retrying.
    Uncertain,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

/// Digest of the ordered batch bytes. It conveys no trust or permission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotId([u8; 32]);

impl SnapshotId {
    fn append(self, bytes: &[u8]) -> Self {
        Self(
            Sha256::new()
                .chain_update(self.0)
                .chain_update(bytes)
                .finalize()
                .into(),
        )
    }
}

/// Hash exact bytes independently of the Git object containing the records.
pub fn content_id(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// Local assessment of one exact evidence revision. Never changes its claim.
#[derive(Debug, PartialEq, Eq)]
pub enum Evidence {
    UnknownReference,
    Redacted,
    Unavailable,
    DigestMismatch,
    DigestMatches,
}

/// A validated, bounded history. Stored adoption and verification are claims.
pub struct Snapshot {
    records: Vec<Value>,
    history: History,
}

struct History {
    id: SnapshotId,
    batches: usize,
    byte_count: usize,
}

impl Snapshot {
    pub fn id(&self) -> SnapshotId {
        self.history.id
    }

    pub fn records(&self) -> &[Value] {
        &self.records
    }

    /// Local v0 array for FMT-03. Sharing it requires a separate export decision.
    pub fn export(&self) -> Result<Vec<u8>, Error> {
        encode(&self.records)
    }

    /// Compare optional caller-supplied bytes without resolving any reference.
    pub fn evidence(&self, id: &str, revision: u32, payload: Option<&[u8]>) -> Evidence {
        let Some(record) = self
            .records
            .iter()
            .find(|r| r["kind"] == "evidence" && r["id"] == id && r["revision"] == revision)
        else {
            return Evidence::UnknownReference;
        };

        match (record["availability"].as_str(), payload) {
            (Some("redacted"), _) => Evidence::Redacted,
            (Some("available"), Some(bytes)) if record["content_id"] == content_id(bytes) => {
                Evidence::DigestMatches
            }
            (Some("available"), Some(_)) => Evidence::DigestMismatch,
            _ => Evidence::Unavailable,
        }
    }
}

fn encode(records: &[Value]) -> Result<Vec<u8>, Error> {
    let mut bytes = serde_json::to_vec(records).map_err(|_| Error::Rejected("encoding"))?;
    bytes.push(b'\n');
    if bytes.len() > MAX_BYTES {
        return Err(Error::Limit);
    }
    Ok(bytes)
}

/// A pinned checkout and its storage directory. Operations perform blocking I/O.
pub struct Store {
    directory: storage::Directory,
    schema: Validator,
}

impl Store {
    /// Initialize a new layout only. Never adopts an existing .mythic entry.
    pub fn create(root: &Path) -> Result<Self, Error> {
        Self::build(storage::Directory::create(root)?)
    }

    /// Open an existing layout without creating files or repairing malformed data.
    pub fn open(root: &Path) -> Result<Self, Error> {
        Self::build(storage::Directory::open(root)?)
    }

    fn build(directory: storage::Directory) -> Result<Self, Error> {
        let schema = serde_json::from_str(SCHEMA).map_err(|_| Error::Rejected("schema"))?;
        let schema = jsonschema::validator_for(&schema).map_err(|_| Error::Rejected("schema"))?;
        Ok(Self { directory, schema })
    }

    // At most 256 records. Compare normalized values, including nested references.
    fn extend(&self, records: &mut Vec<Value>, bytes: &[u8]) -> Result<(), Error> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        for record in decode::batch(bytes)? {
            if record.get("schema_version").is_some_and(|v| v != 0) {
                return Err(Error::UnsupportedVersion);
            }
            if !self.schema.is_valid(&record) {
                return Err(Error::Rejected("invalid_record"));
            }
            let mut replay = false;
            for prior in records.iter().filter(|r| r["id"] == record["id"]) {
                if prior["kind"] != record["kind"] {
                    return Err(Error::Conflict);
                }
                if prior["revision"] == record["revision"] {
                    if *prior != record {
                        return Err(Error::Conflict);
                    }
                    replay = true;
                    break;
                }
            }
            if !replay {
                if records.len() == MAX_RECORDS {
                    return Err(Error::Limit);
                }
                records.push(record);
            }
        }
        Ok(())
    }

    // Recheck the exact disk bytes under exclusive staging without decoding
    // and validating a second copy of the entire record history.
    fn scan(&self, mut visit: impl FnMut(&[u8]) -> Result<(), Error>) -> Result<History, Error> {
        let batches = self.directory.batch_count()?;
        let mut id = SnapshotId([0; 32]);
        let mut byte_count = 0;
        for index in 1..=batches {
            let bytes = self.directory.batch(index, MAX_BYTES - byte_count)?;
            visit(&bytes)?;
            id = id.append(&bytes);
            byte_count += bytes.len();
        }
        self.directory.check()?;
        Ok(History {
            id,
            batches,
            byte_count,
        })
    }

    /// Read contiguous batches in publication order, ignoring incomplete staging.
    pub fn read(&self) -> Result<Snapshot, Error> {
        let mut records = Vec::new();
        let mut encoded = 0;
        let mut history = self.scan(|bytes| {
            let before = records.len();
            self.extend(&mut records, bytes)?;
            if before == records.len() {
                return Err(Error::UnsafeLayout);
            }
            // A compact exponent in an external edit can expand on export.
            encoded += encode(&records[before..])?.len();
            if encoded > MAX_BYTES {
                return Err(Error::Limit);
            }
            Ok(())
        })?;
        history.byte_count = history.byte_count.max(encoded);
        Ok(Snapshot { records, history })
    }

    /// Append only new records. An exact replay against the current snapshot is a no-op.
    ///
    /// The trusted host must explicitly approve the entire normalized addition,
    /// including free text and source references, before staging and again before
    /// publication. Hold authority stable through the effect. Never use repository
    /// data to grant access. A stale or uncertain result requires a fresh read.
    pub fn publish(
        &self,
        expected: SnapshotId,
        input: &[u8],
        mut approve: impl FnMut(&[Value]) -> bool,
    ) -> Result<SnapshotId, Error> {
        let Snapshot {
            mut records,
            history,
        } = self.read()?;
        if history.id != expected {
            return Err(Error::Stale);
        }
        let before = records.len();
        self.extend(&mut records, input)?;
        let additions = &records[before..];
        if additions.is_empty() {
            return Ok(expected);
        }
        let bytes = encode(additions)?;
        if bytes.len() > MAX_BYTES - history.byte_count {
            return Err(Error::Limit);
        }
        if !approve(additions) {
            return Err(Error::Denied);
        }

        self.directory.publish(history.batches + 1, &bytes, || {
            if !approve(additions) {
                return Err(Error::Denied);
            }
            // Exclusive staging serializes cooperative publishers. A writer may
            // have finished between our first read and acquiring the stage.
            if self.scan(|_| Ok(()))?.id != expected {
                return Err(Error::Stale);
            }
            Ok(())
        })?;
        Ok(expected.append(&bytes))
    }
}
