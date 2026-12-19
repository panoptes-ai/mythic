// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Descriptor-relative reads. External data never selects a source path.
use super::{Error, GitState, Inputs, Source};
use mythic_store::{Store, content_id};
use rustix::{
    fs::{self, AtFlags, Mode, OFlags},
    io::Errno,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{File, Metadata},
    io::Read,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};

const MIB: usize = 1 << 20;
const READ: OFlags = OFlags::RDONLY
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK)
    .union(OFlags::NOCTTY);

impl From<Errno> for Error {
    fn from(_: Errno) -> Self {
        Self::Io
    }
}

impl From<std::io::Error> for Error {
    fn from(_: std::io::Error) -> Self {
        Self::Io
    }
}

pub(super) fn valid_source(path: &str) -> bool {
    path.len() <= 512
        && !path.contains(['\0', '\\'])
        && !path.contains(char::is_control)
        && path.split('/').count() <= 16
        && path.split('/').all(|part| {
            !matches!(part, "" | "." | "..")
                && !part.eq_ignore_ascii_case(".git")
                && !part.eq_ignore_ascii_case(".mythic")
        })
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Identity(u64, u64);

fn identity(info: &Metadata) -> Identity {
    Identity(info.dev(), info.ino())
}

fn trusted(file: &File) -> Result<Metadata, Error> {
    let info = file.metadata()?;
    if info.uid() != rustix::process::geteuid().as_raw() || info.mode() & 0o022 != 0 {
        return Err(Error::UnsafePath);
    }
    Ok(info)
}

fn root(path: &Path) -> Result<File, Error> {
    if !path.is_absolute() || path.components().any(|p| p == Component::ParentDir) {
        return Err(Error::UnsafePath);
    }
    let flags = READ | OFlags::DIRECTORY;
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
    trusted(&file)?;
    Ok(file)
}

fn directory(parent: &File, name: &str) -> Result<Option<File>, Error> {
    match fs::openat(
        parent,
        name,
        READ | OFlags::DIRECTORY | OFlags::NOFOLLOW,
        Mode::empty(),
    ) {
        Ok(fd) => {
            let dir = File::from(fd);
            trusted(&dir)?;
            Ok(Some(dir))
        }
        Err(Errno::NOENT) => Ok(None),
        Err(_) => Err(Error::UnsafePath),
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Stamp {
    pub id: Identity,
    len: u64,
    mode: u32,
    modified: (i64, i64),
    changed: (i64, i64),
}

fn stamp(file: &File) -> Result<Stamp, Error> {
    let info = trusted(file)?;
    if !info.is_file() || info.nlink() != 1 {
        return Err(Error::UnsafePath);
    }
    Ok(Stamp {
        id: identity(&info),
        len: info.len(),
        mode: info.mode(),
        modified: (info.mtime(), info.mtime_nsec()),
        changed: (info.ctime(), info.ctime_nsec()),
    })
}

struct ReadFile {
    pin: File,
    stamp: Stamp,
    bytes: Vec<u8>,
}

// Each step is one checked component, even when a directory is exchanged
// during the walk. Only ENOENT is absence.
fn open_file(base: &File, path: &str) -> Result<Option<(File, Stamp)>, Error> {
    let mut dir = None;
    let mut parts = path.split('/');
    let name = parts.next_back().ok_or(Error::UnsafePath)?;
    for component in parts {
        let Some(next) = directory(dir.as_ref().unwrap_or(base), component)? else {
            return Ok(None);
        };
        dir = Some(next);
    }
    let parent = dir.as_ref().unwrap_or(base);
    let initial = match fs::statat(parent, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(entry) => entry,
        Err(Errno::NOENT) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if fs::FileType::from_raw_mode(initial.st_mode) != fs::FileType::RegularFile {
        return Err(Error::UnsafePath);
    }
    let pin = File::from(fs::openat(
        parent,
        name,
        READ | OFlags::NOFOLLOW,
        Mode::empty(),
    )?);
    let pinned = fs::fstat(&pin)?;
    if (initial.st_dev, initial.st_ino) != (pinned.st_dev, pinned.st_ino) {
        return Err(Error::ChangedDuringScan);
    }
    let info = stamp(&pin)?;
    Ok(Some((pin, info)))
}

fn read_file(base: &File, path: &str, limit: usize) -> Result<Option<ReadFile>, Error> {
    let Some((pin, before)) = open_file(base, path)? else {
        return Ok(None);
    };
    let len = usize::try_from(before.len).map_err(|_| Error::Limit)?;
    if len > limit {
        return Err(Error::Limit);
    }
    let mut bytes = vec![0; len];
    (&pin).read_exact(&mut bytes)?;
    if stamp(&pin)? != before {
        return Err(Error::ChangedDuringScan);
    }
    Ok(Some(ReadFile {
        pin,
        stamp: before,
        bytes,
    }))
}

fn git_file(dir: &File, path: &str, limit: usize) -> Result<Vec<u8>, Error> {
    let file = read_file(dir, path, limit)?.ok_or(Error::UnsupportedGit)?;
    if open_file(dir, path)?.is_none_or(|(_, current)| current != file.stamp) {
        return Err(Error::ChangedDuringScan);
    }
    Ok(file.bytes)
}

fn git_line(dir: &File, path: &str) -> Result<String, Error> {
    let mut line =
        String::from_utf8(git_file(dir, path, 512)?).map_err(|_| Error::UnsupportedGit)?;
    if line.ends_with('\n') {
        line.pop();
    }
    Ok(line)
}

fn git_state(dir: &File) -> Result<GitState, Error> {
    let head = git_line(dir, "HEAD")?;
    let (reference, commit) = if let Some(name) = head.strip_prefix("ref: ") {
        // Only a restricted loose local branch name may select another Git file.
        if !name.starts_with("refs/heads/")
            || !valid_source(name)
            || name.contains("..")
            || name
                .split('/')
                .any(|part| part.starts_with('.') || part.ends_with(".lock") || part.ends_with('.'))
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b))
        {
            return Err(Error::UnsupportedGit);
        }
        (Some(name.to_owned()), git_line(dir, name)?)
    } else {
        (None, head)
    };
    if !matches!(commit.len(), 40 | 64)
        || !commit.bytes().all(|b| b.is_ascii_hexdigit())
        || commit.bytes().all(|b| b == b'0')
    {
        return Err(Error::UnsupportedGit);
    }
    match fs::statat(dir, "index.lock", AtFlags::SYMLINK_NOFOLLOW) {
        Ok(_) => return Err(Error::ChangedDuringScan),
        Err(Errno::NOENT) => {}
        Err(e) => return Err(e.into()),
    }
    let index = git_file(dir, "index", 8 * MIB)?;
    if index.len() < 32
        || !matches!(
            index.as_slice(),
            [b'D', b'I', b'R', b'C', 0, 0, 0, 2..=4, ..]
        )
    {
        return Err(Error::UnsupportedGit);
    }
    Ok(GitState {
        reference,
        commit,
        index_digest: content_id(&index),
    })
}

pub(super) struct Pass {
    pub inputs: Inputs,
    pub pins: Vec<File>,
}

impl Pass {
    pub fn agrees(&self, other: &Self) -> bool {
        self.inputs.matches(&other.inputs)
            && self
                .inputs
                .sources
                .values()
                .zip(other.inputs.sources.values())
                .all(|(a, b)| a.stamp == b.stamp)
    }
}

pub(super) struct Checkout {
    pub path: PathBuf,
    root: File,
    git: File,
}

impl Checkout {
    pub fn open(path: &Path) -> Result<Self, Error> {
        let root = root(path)?;
        let git = directory(&root, ".git")?.ok_or(Error::UnsupportedGit)?;
        Ok(Self {
            path: path.into(),
            root,
            git,
        })
    }

    pub fn check(&self) -> Result<(), Error> {
        let current = root(&self.path)?;
        let git = directory(&current, ".git")?.ok_or(Error::UnsupportedGit)?;
        if identity(&trusted(&current)?) != identity(&trusted(&self.root)?)
            || identity(&trusted(&git)?) != identity(&trusted(&self.git)?)
        {
            return Err(Error::ChangedDuringScan);
        }
        Ok(())
    }

    // A slow later read can overlap replacement of an earlier source or
    // one of its parents. Rewalk even absent paths before reporting stability.
    pub fn verify_sources(&self, paths: &BTreeSet<String>, pass: &Pass) -> Result<(), Error> {
        for path in paths {
            let entry = open_file(&self.root, path)?;
            if entry.as_ref().map(|(_, stamp)| stamp)
                != pass.inputs.sources.get(path).map(|s| &s.stamp)
            {
                return Err(Error::ChangedDuringScan);
            }
        }
        self.check()
    }

    pub fn read(&self, paths: &BTreeSet<String>, store: &Store) -> Result<Pass, Error> {
        let mut pins = Vec::new();
        let mut identities = BTreeSet::new();
        let mut sources = BTreeMap::new();
        let mut remaining = 8 * MIB;
        for path in paths {
            let Some(file) = read_file(&self.root, path, remaining.min(MIB))? else {
                continue;
            };
            if !identities.insert(file.stamp.id) {
                return Err(Error::UnsafePath);
            }
            remaining -= file.bytes.len();
            sources.insert(
                path.clone(),
                Source {
                    digest: content_id(&file.bytes),
                    executable: file.stamp.mode & 0o100 != 0,
                    stamp: file.stamp,
                    bytes: file.bytes,
                },
            );
            pins.push(file.pin);
        }
        let store = store.read().map_err(Error::Store)?;
        let git = git_state(&self.git)?;
        self.check()?;
        Ok(Pass {
            inputs: Inputs {
                git,
                store,
                sources,
            },
            pins,
        })
    }
}
