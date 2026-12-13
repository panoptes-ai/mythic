// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! All descendants are fixed single components relative to pinned directories.
use crate::{Error, MAX_RECORDS};
use rustix::{
    fs::{self, AtFlags, Mode, OFlags, RenameFlags},
    io::Errno,
};
use std::{
    fs::File,
    io::{Read, Write},
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};

const DATA: &str = ".mythic";
const PENDING: &str = ".pending";
const IGNORE: &[u8] = b"# Mythic v0\n/*\n!/.gitignore\n!/[0-9][0-9][0-9].json\n";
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

fn root(path: &Path) -> Result<File, Error> {
    if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
        return Err(Error::UnsafeLayout);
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
    let dir = File::from(fd);
    trusted(&dir)?;
    Ok(dir)
}

fn trusted(file: &File) -> Result<(), Error> {
    let info = file.metadata()?;
    if info.uid() != rustix::process::geteuid().as_raw() || info.mode() & 0o022 != 0 {
        return Err(Error::UnsafeLayout);
    }
    Ok(())
}

fn same_entry(dir: &File, name: &str, file: &File) -> Result<(), Error> {
    let current = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
    let pinned = fs::fstat(file)?;
    if (current.st_dev, current.st_ino) != (pinned.st_dev, pinned.st_ino) {
        return Err(Error::Stale);
    }
    Ok(())
}

fn read(dir: &File, name: &str, limit: usize) -> Result<Vec<u8>, Error> {
    // Reject special devices before opening. Recheck the actual descriptor
    // too, since an entry can change between the two system calls.
    let entry = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
    if fs::FileType::from_raw_mode(entry.st_mode) != fs::FileType::RegularFile {
        return Err(Error::UnsafeLayout);
    }
    let file = File::from(fs::openat(
        dir,
        name,
        READ | OFlags::NOFOLLOW,
        Mode::empty(),
    )?);
    let info = file.metadata()?;
    if !info.is_file() || info.nlink() != 1 {
        return Err(Error::UnsafeLayout);
    }
    trusted(&file)?;
    let mut bytes = Vec::new();
    (&file).take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(Error::Limit);
    }
    same_entry(dir, name, &file)?;
    Ok(bytes)
}

fn create_file(dir: &File, name: &str) -> Result<File, Errno> {
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    fs::openat(dir, name, flags, Mode::RUSR | Mode::WUSR).map(File::from)
}

pub(super) struct Directory {
    root: File,
    data: File,
}

impl Directory {
    pub fn create(path: &Path) -> Result<Self, Error> {
        let root = root(path)?;
        fs::mkdirat(&root, DATA, Mode::RWXU)?;
        let dir = Self::pin(root)?;
        let mut ignore = create_file(&dir.data, ".gitignore")?;
        ignore.write_all(IGNORE)?;
        ignore.sync_all()?;
        dir.data.sync_all()?;
        dir.root.sync_all()?;
        dir.check()?;
        Ok(dir)
    }

    pub fn open(path: &Path) -> Result<Self, Error> {
        let dir = Self::pin(root(path)?)?;
        dir.check()?;
        Ok(dir)
    }

    fn pin(root: File) -> Result<Self, Error> {
        let data = File::from(fs::openat(
            &root,
            DATA,
            READ | OFlags::DIRECTORY | OFlags::NOFOLLOW,
            Mode::empty(),
        )?);
        trusted(&data)?;
        Ok(Self { root, data })
    }

    pub fn check(&self) -> Result<(), Error> {
        trusted(&self.root)?;
        trusted(&self.data)?;
        same_entry(&self.root, DATA, &self.data)?;
        if read(&self.data, ".gitignore", IGNORE.len())? != IGNORE {
            return Err(Error::UnsafeLayout);
        }
        Ok(())
    }

    pub fn batch_count(&self) -> Result<usize, Error> {
        self.check()?;
        let mut count = 0;
        for entry in fs::Dir::read_from(&self.data)? {
            match entry?.file_name().to_bytes() {
                b"." | b".." | b".gitignore" | b".pending" | b"local" => continue,
                name if name
                    .strip_suffix(b".json")
                    .is_some_and(|n| n.len() == 3 && n.iter().all(u8::is_ascii_digit)) =>
                {
                    count += 1;
                    if count > MAX_RECORDS {
                        return Err(Error::Limit);
                    }
                }
                _ => return Err(Error::UnsafeLayout),
            }
        }
        // Opening exactly 001..=count also rejects gaps and stray numbers.
        Ok(count)
    }

    pub fn batch(&self, index: usize, limit: usize) -> Result<Vec<u8>, Error> {
        read(&self.data, &format!("{index:03}.json"), limit)
    }

    pub fn publish(
        &self,
        index: usize,
        bytes: &[u8],
        recheck: impl FnOnce() -> Result<(), Error>,
    ) -> Result<(), Error> {
        self.check()?;
        if (self.root.metadata()?.mode() & self.data.metadata()?.mode()) & 0o200 == 0 {
            return Err(Error::Io);
        }
        let mut pending = create_file(&self.data, PENDING).map_err(|err| {
            if err == Errno::EXIST {
                Error::Pending
            } else {
                Error::Io
            }
        })?;
        let name = format!("{index:03}.json");
        let commit = || -> Result<(), Error> {
            pending.write_all(bytes)?;
            pending.sync_all()?;
            recheck()?;
            self.check()?;
            if read(&self.data, PENDING, bytes.len())? != bytes {
                return Err(Error::Stale);
            }
            same_entry(&self.data, PENDING, &pending)?;
            fs::renameat_with(
                &self.data,
                PENDING,
                &self.data,
                name.as_str(),
                RenameFlags::NOREPLACE,
            )?;
            Ok(())
        };
        if let Err(reason) = commit() {
            // Never clean up someone else's stage, including a substituted link.
            same_entry(&self.data, PENDING, &pending)?;
            fs::unlinkat(&self.data, PENDING, AtFlags::empty())?;
            return Err(reason);
        }
        // Once renamed, failure to confirm durability cannot imply rollback.
        self.data.sync_all().map_err(|_| Error::Uncertain)?;
        same_entry(&self.data, &name, &pending).map_err(|_| Error::Uncertain)?;
        self.check().map_err(|_| Error::Uncertain)
    }
}
