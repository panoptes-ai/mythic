// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Ordered local evidence for Mythic v0. See the crate README for custody,
//! persistence, recovery and the limits of verification.
//!
//! The trusted host supplies a private directory handle and independently
//! retained checkpoints. History never interprets repository paths or grants.

mod entry;
mod export;

pub use entry::*;
pub use export::Export;

use rustix::fs::{Mode, OFlags, openat};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fmt,
    fs::{File, TryLockError},
    io::{self, BufReader, Read, Seek, Write},
    os::unix::fs::MetadataExt,
};

const MAGIC: &[u8; 16] = b"mythic-audit/v1\0";
const HEADER: usize = 32;
const FRAME: usize = 1024;
/// Rotate to another independently anchored store before exceeding 64 MiB of entries.
pub const MAX_ENTRIES: u32 = 65_536;

/// Errors exclude paths, payloads, parser diagnostics and raw OS messages.
#[derive(Debug, Eq, PartialEq)]
pub enum AuditError {
    Io(io::ErrorKind),
    Busy,
    UnsafeStore,
    InvalidEntry,
    RevisionConflict,
    Limit,
    Unverified,
    Changed,
}

impl fmt::Display for AuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "audit {self:?}")
    }
}

impl std::error::Error for AuditError {}

impl From<io::Error> for AuditError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

/// Keep the whole value in a trusted, rollback-resistant location outside the store.
/// Deserialization alone cannot establish trust.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[must_use]
pub struct Checkpoint {
    count: u32,
    digest: [u8; 32],
}

impl Checkpoint {
    pub fn count(self) -> u32 {
        self.count
    }

    fn end(self) -> u64 {
        HEADER as u64 + u64::from(self.count) * FRAME as u64
    }

    // Fixed widths bind order and boundaries without a signing canonicalization.
    fn extend(self, frame: &[u8; FRAME]) -> Self {
        Self {
            count: self.count + 1,
            digest: Sha256::new()
                .chain_update(self.digest)
                .chain_update(frame)
                .finalize()
                .into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Integrity {
    MissingCheckpoint,
    Truncated,
    Mismatch,
    VerifiedPrefix,
    Verified,
}

/// Exactly the first `covered` entries match the supplied trusted checkpoint.
/// Bytes after that boundary and history predating creation remain unverifiable.
#[derive(Debug, Eq, PartialEq, Serialize)]
#[must_use]
pub struct Verification {
    pub checkpoint: Option<Checkpoint>,
    pub integrity: Integrity,
    pub covered: u32,
    pub store_bytes: u64,
}

/// Holds an exclusive, nonblocking advisory lock until dropped. Use on a worker thread.
pub struct History {
    file: File,
}

impl History {
    /// Create once beneath an already pinned, private directory. Supply a fresh log ID.
    pub fn create(directory: &File, id: Id) -> Result<(Self, Checkpoint), AuditError> {
        let mut history = Self::lock(directory, OFlags::CREATE | OFlags::EXCL)?;
        let mut header = [0; HEADER];
        header[..MAGIC.len()].copy_from_slice(MAGIC);
        header[MAGIC.len()..].copy_from_slice(id.0.as_bytes());
        history.file.write_all(&header)?;
        history.file.sync_all()?;
        directory.sync_all()?;
        Ok((
            history,
            Checkpoint {
                count: 0,
                digest: Sha256::digest(header).into(),
            },
        ))
    }

    /// Open an existing history without creating, repairing or trusting it.
    pub fn open(directory: &File) -> Result<Self, AuditError> {
        Self::lock(directory, OFlags::empty())
    }

    fn lock(directory: &File, creation: OFlags) -> Result<Self, AuditError> {
        let parent = directory.metadata()?;
        if !parent.is_dir() || parent.mode() & 0o077 != 0 {
            return Err(AuditError::UnsafeStore);
        }
        let flags = OFlags::RDWR
            | OFlags::APPEND
            | OFlags::NOFOLLOW
            | OFlags::NONBLOCK
            | OFlags::CLOEXEC
            | OFlags::NOCTTY
            | creation;
        let file = File::from(
            openat(directory, "history", flags, Mode::RUSR | Mode::WUSR)
                .map_err(io::Error::from)?,
        );
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.uid() != parent.uid() {
            return Err(AuditError::UnsafeStore);
        }
        file.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => AuditError::Busy,
            TryLockError::Error(error) => error.into(),
        })?;
        let history = Self { file };
        history.size()?;
        Ok(history)
    }

    fn size(&self) -> Result<u64, AuditError> {
        let metadata = self.file.metadata()?;
        if metadata.nlink() != 1 || metadata.mode() & 0o077 != 0 {
            return Err(AuditError::UnsafeStore);
        }
        Ok(metadata.len())
    }

    /// Pass None for absent or untrusted anchors. A matching prefix says nothing
    /// about a later suffix, omitted operations or the truth of a claim.
    pub fn verify(&mut self, trusted: Option<Checkpoint>) -> Result<Verification, AuditError> {
        self.scan(trusted, |_, _| Ok(()))
    }

    // Only the bounded export collector may see frames before the digest matches.
    // It must never release any entries if prefix verification fails.
    fn scan(
        &mut self,
        trusted: Option<Checkpoint>,
        mut visit: impl FnMut(u32, &[u8; FRAME]) -> Result<(), AuditError>,
    ) -> Result<Verification, AuditError> {
        let size = self.size()?;
        let mut report = Verification {
            checkpoint: trusted,
            integrity: Integrity::MissingCheckpoint,
            covered: 0,
            store_bytes: size,
        };
        let Some(anchor) = trusted else {
            return Ok(report);
        };
        if anchor.count > MAX_ENTRIES {
            return Err(AuditError::Limit);
        }
        if size < anchor.end() {
            report.integrity = Integrity::Truncated;
            return Ok(report);
        }
        self.file.rewind()?;
        let mut reader = BufReader::new((&self.file).take(anchor.end()));
        let mut header = [0; HEADER];
        reader.read_exact(&mut header)?;
        let mut current = Checkpoint {
            count: 0,
            digest: Sha256::digest(header).into(),
        };
        let mut frame = [0; FRAME];
        for index in 0..anchor.count {
            reader.read_exact(&mut frame)?;
            current = current.extend(&frame);
            visit(index, &frame)?;
        }
        if size != self.size()? {
            return Err(AuditError::Changed);
        }
        if !header.starts_with(MAGIC) || current != anchor {
            report.integrity = Integrity::Mismatch;
        } else {
            report.covered = anchor.count;
            report.integrity = if size == anchor.end() {
                Integrity::Verified
            } else {
                Integrity::VerifiedPrefix
            };
        }
        Ok(report)
    }

    /// Explicitly discard only an incomplete frame immediately after the last
    /// retained checkpoint. Preserve complete, unacknowledged frames for review.
    pub fn recover(&mut self, trusted: Checkpoint) -> Result<u64, AuditError> {
        let report = self.verify(Some(trusted))?;
        match report.integrity {
            Integrity::Verified => return Ok(0),
            Integrity::VerifiedPrefix if report.store_bytes - trusted.end() < FRAME as u64 => (),
            _ => return Err(AuditError::Unverified),
        }
        self.file.set_len(trusted.end())?;
        self.file.sync_all()?;
        Ok(report.store_bytes - trusted.end())
    }

    /// Verify the entire existing history once before a sequence of appends.
    pub fn writer(&mut self, trusted: Checkpoint) -> Result<Writer<'_>, AuditError> {
        if self.verify(Some(trusted))?.integrity != Integrity::Verified {
            return Err(AuditError::Unverified);
        }
        Ok(Writer {
            history: self,
            head: trusted,
        })
    }
}

/// A writer borrows the locked store. Retain each returned checkpoint before
/// continuing. On an I/O error, drop the writer and verify the store again.
pub struct Writer<'a> {
    history: &'a mut History,
    head: Checkpoint,
}

impl Writer<'_> {
    /// Append one host observation in sequence and sync it before returning its anchor.
    pub fn append(&mut self, entry: &Entry) -> Result<Checkpoint, AuditError> {
        if self.head.count >= MAX_ENTRIES {
            return Err(AuditError::Limit);
        }
        entry.validate()?;
        let mut frame = [b' '; FRAME];
        serde_json::to_writer(&mut frame[..], entry).map_err(|_| AuditError::InvalidEntry)?;
        if self.history.size()? != self.head.end() {
            return Err(AuditError::Changed);
        }
        self.history.file.write_all(&frame)?;
        self.history.file.sync_all()?;
        let next = self.head.extend(&frame);
        if self.history.size()? != next.end() {
            return Err(AuditError::Changed);
        }
        self.head = next;
        Ok(self.head)
    }
}
