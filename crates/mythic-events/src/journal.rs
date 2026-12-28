// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! The host retains both the audit head and the stream anchor independently.
//! Neither the file nor an adapter can supply its own expected digest.

use crate::Error;
use mythic_audit::{Checkpoint, History, Integrity};
use mythic_runtime::{Event, MAX_EVENTS, Status, TaskId};
use rustix::fs::{Mode, OFlags, openat};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, BufReader, Read, Write},
    os::unix::fs::MetadataExt,
};

const MAGIC: &[u8] = b"mythic-events/v1\0";
const HEADER: usize = MAGIC.len() + 32;
const FRAME: usize = 2048;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    audit: Checkpoint,
    digest: [u8; 32],
}

impl Anchor {
    pub fn audit(self) -> Checkpoint {
        self.audit
    }

    pub fn count(self) -> u32 {
        self.audit.count()
    }

    fn end(self) -> u64 {
        HEADER as u64 + u64::from(self.count()) * FRAME as u64
    }
}

fn extend(previous: [u8; 32], frame: &[u8; FRAME]) -> [u8; 32] {
    Sha256::new()
        .chain_update(previous)
        .chain_update(frame)
        .finalize()
        .into()
}

fn size(file: &File) -> Result<u64, Error> {
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.mode() & 0o077 != 0 {
        return Err(Error::UnsafeStore);
    }
    Ok(meta.len())
}

fn open(directory: &File, access: OFlags) -> Result<File, Error> {
    let parent = directory.metadata()?;
    if !parent.is_dir() || parent.mode() & 0o077 != 0 {
        return Err(Error::UnsafeStore);
    }
    let flags = access | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY;
    let file = File::from(
        openat(directory, "events", flags, Mode::RUSR | Mode::WUSR).map_err(io::Error::from)?,
    );
    if file.metadata()?.uid() != parent.uid() {
        return Err(Error::UnsafeStore);
    }
    size(&file)?;
    file.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => Error::Busy,
        std::fs::TryLockError::Error(e) => e.into(),
    })?;
    Ok(file)
}

pub(crate) struct Journal<'a> {
    file: File,
    pub head: Anchor,
    retain: Box<dyn FnMut(Anchor) -> Result<(), mythic_runtime::RetentionError> + 'a>,
}

impl<'a> Journal<'a> {
    pub fn create(
        directory: &File,
        genesis: Checkpoint,
        mut retain: impl FnMut(Anchor) -> Result<(), mythic_runtime::RetentionError> + 'a,
    ) -> Result<Self, Error> {
        let mut file = open(
            directory,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::APPEND,
        )?;
        let mut header = [0; HEADER];
        let (magic, history) = header.split_at_mut(MAGIC.len());
        magic.copy_from_slice(MAGIC);
        let identity = serde_json::to_vec(&genesis).map_err(|_| Error::Unverified)?;
        history.copy_from_slice(&Sha256::digest(identity));
        file.write_all(&header)?;
        file.sync_all()?;
        directory.sync_all()?;
        let head = Anchor {
            audit: genesis,
            digest: Sha256::digest(header).into(),
        };
        retain(head).map_err(|_| Error::Retention)?;
        Ok(Self {
            file,
            head,
            retain: Box::new(retain),
        })
    }

    pub fn append(&mut self, events: &[Event], audit: Checkpoint) -> Result<(), Error> {
        if events.is_empty() {
            return Ok(());
        }
        if self.head.end() != size(&self.file)? {
            return Err(Error::Changed);
        }
        let mut digest = self.head.digest;
        let mut count = self.head.count();
        for event in events {
            count += 1;
            if event.sequence != count || count as usize > MAX_EVENTS {
                return Err(Error::Changed);
            }
            let mut frame = [b' '; FRAME];
            wire::Record::serialize(event, &mut serde_json::Serializer::new(&mut frame[..]))
                .map_err(|_| Error::Capacity)?;
            self.file.write_all(&frame)?;
            digest = extend(digest, &frame);
        }
        let next = Anchor { audit, digest };
        self.file.sync_all()?;
        if audit.count() != count || size(&self.file)? != next.end() {
            return Err(Error::Changed);
        }
        (self.retain)(next).map_err(|_| Error::Retention)?;
        self.head = next;
        Ok(())
    }
}

/// A verified historical prefix. It cannot issue commands or restart a task.
#[derive(Debug)]
pub struct Replay {
    events: Vec<Event>,
    pub audit_suffix: bool,
    pub stream_suffix_bytes: u64,
}

impl Replay {
    /// Require the latest independent anchor and exact ends in both stores.
    pub fn open(
        directory: &File,
        history: &mut History,
        trusted: Option<Anchor>,
    ) -> Result<Self, Error> {
        let replay = Self::inspect_prefix(directory, history, trusted)?;
        if replay.audit_suffix || replay.stream_suffix_bytes != 0 {
            return Err(Error::Unverified);
        }
        Ok(replay)
    }

    /// For investigation after a stop. Never interpret or truncate a suffix.
    pub fn inspect_prefix(
        directory: &File,
        history: &mut History,
        trusted: Option<Anchor>,
    ) -> Result<Self, Error> {
        let head = trusted.ok_or(Error::Unverified)?;
        let count = head.count() as usize;
        if count > MAX_EVENTS {
            return Err(Error::Capacity);
        }
        let file = open(directory, OFlags::RDONLY)?;
        let len = size(&file)?;
        let stream_suffix_bytes = len.checked_sub(head.end()).ok_or(Error::Unverified)?;
        let audit_suffix = match history
            .verify(Some(head.audit))
            .map_err(Error::Audit)?
            .integrity
        {
            Integrity::Verified => false,
            Integrity::VerifiedPrefix => true,
            _ => return Err(Error::Unverified),
        };
        let mut reader = BufReader::new((&file).take(head.end()));
        let mut header = [0; HEADER];
        reader.read_exact(&mut header)?;
        if !header.starts_with(MAGIC) {
            return Err(Error::Unverified);
        }
        let mut digest = Sha256::digest(header).into();
        let mut events = Vec::with_capacity(count);
        for sequence in 1..=head.count() {
            let mut frame = [0; FRAME];
            reader.read_exact(&mut frame)?;
            digest = extend(digest, &frame);
            let mut decoder = serde_json::Deserializer::from_slice(&frame);
            let event = wire::Record::deserialize(&mut decoder).map_err(|_| Error::Unverified)?;
            if decoder.end().is_err() || event.sequence != sequence {
                return Err(Error::Unverified);
            }
            events.push(event);
        }
        if digest != head.digest || size(&file)? != len {
            return Err(Error::Unverified);
        }
        Ok(Self {
            events,
            audit_suffix,
            stream_suffix_bytes,
        })
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Recorded state at the last verified event, never proof of current liveness.
    pub fn status(&self, task: TaskId) -> Option<Status> {
        self.events
            .iter()
            .rev()
            .find(|e| e.task == task)
            .map(|e| e.status)
    }
}

// Mirror the exact RUN-01 types without changing their public serialization
// contract. A new command or phase requires an explicit storage decision.
mod wire {
    use mythic_audit::{Entry, Id, Reference};
    use mythic_runtime::{Command, Event, Phase, Rejection, Status, TaskId};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    #[serde(remote = "Event", deny_unknown_fields)]
    pub(super) struct Record {
        sequence: u32,
        #[serde(with = "Task")]
        task: TaskId,
        #[serde(with = "Action")]
        command: Command,
        entry: Entry,
        policy_revision: u64,
        missing: Option<String>,
        #[serde(with = "State")]
        status: Status,
        #[serde(serialize_with = "save", deserialize_with = "load")]
        rejection: Option<Rejection>,
    }

    #[derive(Serialize, Deserialize)]
    #[serde(remote = "TaskId")]
    struct Task(Id);

    #[derive(Serialize, Deserialize)]
    #[serde(remote = "Command")]
    enum Action {
        Dispatch,
        Observe,
        Recheck,
        Cancel,
        ConfirmCancellation,
        Disconnect,
        Recover,
        Fail,
        Evidence(Reference),
    }

    #[derive(Serialize, Deserialize)]
    #[serde(remote = "Status", deny_unknown_fields)]
    struct State {
        #[serde(with = "Stage")]
        phase: Phase,
        observed: bool,
    }
    #[derive(Serialize, Deserialize)]
    #[serde(remote = "Phase")]
    enum Stage {
        Active { connected: bool, cancelling: bool },
        Completed,
        Failed,
        Cancelled,
        Denied,
        Revoked,
        Unsupported,
        Interrupted,
    }

    #[derive(Serialize, Deserialize)]
    #[serde(remote = "Rejection")]
    enum Reason {
        Terminal,
        Disconnected,
        AlreadyConnected,
        CancellationPending,
        CancellationNotRequested,
        MissingObservation,
        WrongEvidence,
        StalePolicy,
    }

    #[derive(Serialize, Deserialize)]
    struct Rejected(#[serde(with = "Reason")] Rejection);
    fn save<S: Serializer>(value: &Option<Rejection>, serializer: S) -> Result<S::Ok, S::Error> {
        value.map(Rejected).serialize(serializer)
    }
    fn load<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Rejection>, D::Error> {
        Ok(Option::<Rejected>::deserialize(deserializer)?.map(|v| v.0))
    }
}
