// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

//! A private append-only journal and a separately protected sequence of
//! commitments. A crash between the two syncs leaves an explicit mismatch.
use std::{
    fs::{File, TryLockError},
    io::{Read, Seek, Write},
    os::unix::fs::MetadataExt,
};

use rustix::{
    fs::{Mode, OFlags, openat},
    process::geteuid,
};
use sha2::{Digest, Sha256};

use crate::{Error, Event, Result, Stores};

const MAX_FRAME: usize = 2048;
const MAX_FRAMES: usize = 256;
type DigestBytes = [u8; 32];

struct Pinned<'a> {
    directory: &'a File,
    name: &'static str,
    file: File,
}

fn open(directory: &File, name: &str, creation: OFlags) -> Result<File> {
    let dir = directory.metadata()?;
    if !dir.is_dir() || dir.uid() != geteuid().as_raw() || dir.mode() & 0o077 != 0 {
        return Err(Error::Unsafe);
    }
    let access = if creation.is_empty() {
        OFlags::RDONLY
    } else {
        OFlags::RDWR | OFlags::APPEND
    };
    let flags =
        access | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC | creation;
    let file = File::from(
        openat(directory, name, flags, Mode::RUSR | Mode::WUSR).map_err(std::io::Error::from)?,
    );
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.uid() != dir.uid() || meta.mode() & 0o7077 != 0
    {
        return Err(Error::Unsafe);
    }
    Ok(file)
}

fn identity(file: &File) -> Result<(u64, u64)> {
    let meta = file.metadata()?;
    Ok((meta.dev(), meta.ino()))
}

impl<'a> Pinned<'a> {
    fn pin(directory: &'a File, name: &'static str, flags: OFlags) -> Result<Self> {
        let file = open(directory, name, flags)?;
        Ok(Self {
            directory,
            name,
            file,
        })
    }

    fn check(&self) -> Result<()> {
        let current = open(self.directory, self.name, OFlags::empty())?;
        if identity(&current)? != identity(&self.file)? {
            return Err(Error::Changed);
        }
        Ok(())
    }

    fn read(&mut self, max: usize) -> Result<Vec<u8>> {
        self.check()?;
        self.file.rewind()?;
        let mut bytes = Vec::new();
        (&self.file).take(max as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > max {
            return Err(Error::Limit);
        }
        Ok(bytes)
    }

    fn append(&mut self, bytes: &[u8], expected: usize) -> Result<()> {
        self.check()?;
        if self.file.metadata()?.len() != expected as u64 {
            return Err(Error::Changed);
        }
        self.file.write_all(bytes)?;
        self.file.sync_all()?;
        self.check()
    }
}

pub(crate) struct Journal<'a> {
    events: Pinned<'a>,
    pins: Pinned<'a>,
    audit: Pinned<'a>,
    count: usize,
    bytes: usize,
    digest: DigestBytes,
}

impl<'a> Journal<'a> {
    pub(crate) fn lock(stores: Stores<'a>, create: bool) -> Result<Self> {
        let [records, holder, audit] = [
            identity(stores.records)?,
            identity(stores.holder)?,
            identity(stores.audit)?,
        ];
        if records == holder || records == audit || holder == audit {
            return Err(Error::Unsafe);
        }
        let flags = if create {
            OFlags::CREATE | OFlags::EXCL
        } else {
            OFlags::empty()
        };
        let events = Pinned::pin(stores.records, "restart", flags)?;
        events.file.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => Error::Busy,
            TryLockError::Error(io) => io.into(),
        })?;
        let pins = Pinned::pin(stores.holder, "pins", flags)?;
        let audit = Pinned::pin(stores.audit, "history", OFlags::empty())?;
        if create {
            stores.records.sync_all()?;
            stores.holder.sync_all()?;
        }
        let mut journal = Self {
            events,
            pins,
            audit,
            count: 0,
            bytes: 0,
            digest: [0; 32],
        };
        journal.digest = journal.seed()?;
        Ok(journal)
    }

    // Prevent even byte-identical replacement of a file between opens.
    fn seed(&self) -> Result<DigestBytes> {
        let mut hash = Sha256::new().chain_update(b"mythic-recovery/v1");
        for pinned in [&self.events, &self.pins, &self.audit] {
            let (device, inode) = identity(&pinned.file)?;
            hash.update(device.to_le_bytes());
            hash.update(inode.to_le_bytes());
        }
        Ok(hash.finalize().into())
    }

    pub(crate) fn check(&self) -> Result<()> {
        self.audit.check()?;
        self.events.check()?;
        self.pins.check()?;
        if self.events.file.metadata()?.len() != self.bytes as u64
            || self.pins.file.metadata()?.len() != (self.count * 32) as u64
        {
            return Err(Error::Changed);
        }
        Ok(())
    }

    pub(crate) fn load(&mut self) -> Result<Vec<Event>> {
        let mut events = Vec::new();
        self.scan(|line| {
            events.push(serde_json::from_slice(line).map_err(|_| Error::Corrupt)?);
            Ok(())
        })?;
        Ok(events)
    }

    /// Check the entire prefix against the locked owner's last sync, including
    /// equal-length changes. Never adopt a different head while waiting.
    pub(crate) fn recheck(&mut self) -> Result<()> {
        self.scan(|_| Ok(()))
    }

    fn scan(&mut self, mut visit: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
        let bytes = self.events.read(MAX_FRAMES * MAX_FRAME)?;
        let pins = self.pins.read(MAX_FRAMES * 32)?;
        let mut digest = self.seed()?;
        let (anchors, remainder) = pins.as_chunks::<32>();
        if !remainder.is_empty() || anchors.is_empty() {
            return Err(Error::Corrupt);
        }
        let mut anchors = anchors.iter();
        for line in bytes.split_inclusive(|b| *b == b'\n') {
            if line.len() > MAX_FRAME || !line.ends_with(b"\n") {
                return Err(Error::Corrupt);
            }
            digest = extend(digest, line);
            if anchors.next() != Some(&digest) {
                return Err(Error::Corrupt);
            }
            visit(line)?;
        }
        if anchors.next().is_some() || (self.count != 0 && digest != self.digest) {
            return Err(Error::Corrupt);
        }
        self.bytes = bytes.len();
        self.count = pins.len() / 32;
        self.digest = digest;
        self.check()
    }

    pub(crate) fn reserve_frame(&self) -> Result<()> {
        if self.count >= MAX_FRAMES {
            return Err(Error::Limit);
        }
        self.check()
    }

    pub(crate) fn append(&mut self, event: &Event) -> Result<()> {
        let mut line = serde_json::to_vec(event).map_err(|_| Error::Invalid)?;
        line.push(b'\n');
        if line.len() > MAX_FRAME {
            return Err(Error::Limit);
        }
        let digest = extend(self.digest, &line);
        self.reserve_frame()?;
        if self.count > 0 {
            self.recheck()?;
        }
        self.events.append(&line, self.bytes)?;
        self.pins.append(&digest, self.count * 32)?;
        self.digest = digest;
        self.bytes += line.len();
        self.count += 1;
        self.check()
    }
}

fn extend(previous: DigestBytes, line: &[u8]) -> DigestBytes {
    Sha256::new()
        .chain_update(previous)
        .chain_update(line)
        .finalize()
        .into()
}
