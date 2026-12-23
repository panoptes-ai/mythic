// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Resolve one listed component at a time beneath an open directory.
use super::{Access, Candidate, Entry, Listing, Skip};
use rustix::fs::{self, AtFlags, FileType, Mode, OFlags};
use std::{
    collections::BTreeMap,
    fs::{File, Metadata},
    io::Read,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};

const MIB: usize = 1 << 20;
const READ: OFlags = OFlags::RDONLY
    .union(OFlags::CLOEXEC)
    .union(OFlags::NOCTTY)
    .union(OFlags::NONBLOCK);

impl From<rustix::io::Errno> for Skip {
    fn from(_: rustix::io::Errno) -> Self {
        Self::Unreadable
    }
}

impl From<std::io::Error> for Skip {
    fn from(_: std::io::Error) -> Self {
        Self::Unreadable
    }
}

fn trusted(file: &File) -> Result<Metadata, Skip> {
    let info = file.metadata()?;
    if info.uid() != rustix::process::geteuid().as_raw()
        || info.mode() & 0o022 != 0
        || info.mode() & 0o400 == 0
    {
        return Err(Skip::Permissions);
    }
    Ok(info)
}

fn same_entry(a: &fs::Stat, b: &fs::Stat) -> bool {
    a.st_dev == b.st_dev
        && a.st_ino == b.st_ino
        && a.st_mode == b.st_mode
        && a.st_nlink == b.st_nlink
}

fn changed(before: &Metadata, after: &Metadata) -> bool {
    (
        before.ctime(),
        before.ctime_nsec(),
        before.mtime(),
        before.mtime_nsec(),
    ) != (
        after.ctime(),
        after.ctime_nsec(),
        after.mtime(),
        after.mtime_nsec(),
    )
}

fn open_root(path: &Path) -> Result<File, Skip> {
    if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
        return Err(Skip::UnsafeName);
    }
    if path.iter().any(|name| {
        let bytes = name.as_encoded_bytes();
        bytes.eq_ignore_ascii_case(b".git") || bytes.eq_ignore_ascii_case(b".mythic")
    }) {
        return Err(Skip::Private);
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
    let root = File::from(fd);
    trusted(&root)?;
    Ok(root)
}

pub(super) struct Root {
    pub path: PathBuf,
    pin: File,
}

impl Root {
    pub fn open(path: &Path) -> Result<Self, Skip> {
        Ok(Self {
            path: path.into(),
            pin: open_root(path)?,
        })
    }

    pub fn check(&self) -> Result<(), Skip> {
        let current = open_root(&self.path)?.metadata()?;
        let pinned = trusted(&self.pin)?;
        if (current.dev(), current.ino()) != (pinned.dev(), pinned.ino()) {
            return Err(Skip::Changed);
        }
        Ok(())
    }

    pub fn discover(
        &self,
        mut approve: impl FnMut(&str, Access) -> bool,
    ) -> Result<(Listing, BTreeMap<String, String>), Skip> {
        self.check()?;
        if !approve("", Access::List) {
            return Err(Skip::Denied);
        }
        self.check()?;
        let mut walk = Walk {
            listing: Listing::default(),
            files: BTreeMap::new(),
            remaining: 8 * MIB,
            entries: 512,
            approve: &mut approve,
        };
        walk.visit(&self.pin, "", 0)?;
        self.check()?;
        Ok((walk.listing, walk.files))
    }
}

struct Walk<'a> {
    listing: Listing,
    files: BTreeMap<String, String>,
    remaining: usize,
    entries: usize,
    approve: &'a mut dyn FnMut(&str, Access) -> bool,
}

impl Walk<'_> {
    fn omit(&mut self, reason: Skip) {
        *self.listing.omissions.entry(reason).or_default() += 1;
    }

    fn visit(&mut self, dir: &File, prefix: &str, depth: usize) -> Result<(), Skip> {
        // Charge even invalid and hidden names. Group before granting access
        // so neither spelling of a case collision wins by enumeration order.
        let mut names = BTreeMap::new();
        for item in fs::Dir::read_from(dir)? {
            let item = item?;
            let raw = item.file_name().to_bytes();
            if matches!(raw, b"." | b"..") {
                continue;
            }
            if self.entries == 0 {
                self.omit(Skip::EntryLimit);
                // An unseen sibling may be an alias. Don't read a partial directory.
                return if prefix.is_empty() {
                    Ok(())
                } else {
                    Err(Skip::EntryLimit)
                };
            }
            self.entries -= 1;
            let Ok(name) = str::from_utf8(raw) else {
                self.omit(Skip::UnsafeName);
                continue;
            };
            if name.starts_with('.') {
                self.omit(Skip::Private);
                continue;
            }
            if name.contains(['/', '\\', ':'])
                || name.contains(char::is_control)
                || name.ends_with([' ', '.'])
                || prefix.len() + name.len() > 512
            {
                self.omit(Skip::UnsafeName);
                continue;
            }
            names
                .entry(name.to_lowercase())
                .or_insert_with(Vec::new)
                .push((name.to_owned(), item.ino()));
        }
        for group in names.into_values() {
            let alias = group.len() > 1;
            for (name, ino) in group {
                let path = format!("{prefix}{name}");
                let entry = if alias {
                    Entry::Skipped(Skip::Alias)
                } else {
                    self.entry(dir, &name, ino, &path, depth)
                        .unwrap_or_else(Entry::Skipped)
                };
                self.listing.entries.insert(path, entry);
            }
        }
        Ok(())
    }

    fn entry(
        &mut self,
        dir: &File,
        name: &str,
        ino: u64,
        path: &str,
        depth: usize,
    ) -> Result<Entry, Skip> {
        let listed = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
        let (access, flags) = match FileType::from_raw_mode(listed.st_mode) {
            FileType::Directory if depth >= 15 => return Err(Skip::DepthLimit),
            FileType::Directory => (Access::List, READ | OFlags::DIRECTORY),
            FileType::RegularFile if listed.st_nlink != 1 => return Err(Skip::Alias),
            FileType::RegularFile => (Access::Read, READ),
            _ => return Err(Skip::LinkOrSpecial),
        };
        if (access == Access::List
            && matches!(name, "target" | "dist" | "generated" | "node_modules"))
            || name.ends_with(".min.js")
            || name.contains(".generated.")
        {
            return Err(Skip::Generated);
        }
        let parent = trusted(dir)?;
        if !(self.approve)(path, access) {
            return Err(Skip::Denied);
        }
        // Approval may take time. Refuse changed parents and replacements
        // (including devices) before opening. Recheck the descriptor as well.
        let current = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
        if changed(&parent, &trusted(dir)?) || !same_entry(&listed, &current) {
            return Err(Skip::Changed);
        }
        let file = File::from(fs::openat(
            dir,
            name,
            flags | OFlags::NOFOLLOW,
            Mode::empty(),
        )?);
        let info = trusted(&file)?;
        if !same_entry(&listed, &fs::fstat(&file)?)
            || info.ino() != ino
            || info.dev() != parent.dev()
        {
            return Err(Skip::Changed);
        }
        if access == Access::List {
            self.visit(&file, &format!("{path}/"), depth + 1)?;
            return Ok(Entry::Directory);
        }
        self.read(dir, name, path, &file, &info)
    }

    fn read(
        &mut self,
        dir: &File,
        name: &str,
        path: &str,
        mut file: &File,
        info: &Metadata,
    ) -> Result<Entry, Skip> {
        if !info.is_file() || info.nlink() != 1 {
            return Err(Skip::Alias);
        }
        let len = usize::try_from(info.len()).map_err(|_| Skip::TooLarge)?;
        if len > MIB {
            return Err(Skip::TooLarge);
        }
        self.remaining = self.remaining.checked_sub(len).ok_or(Skip::ByteLimit)?;
        let mut bytes = vec![0; len];
        file.read_exact(&mut bytes)?;
        let after = trusted(file)?;
        let current = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
        if after.len() != info.len()
            || after.nlink() != 1
            || changed(info, &after)
            || !same_entry(&current, &fs::fstat(file)?)
        {
            return Err(Skip::Changed);
        }
        let text = String::from_utf8(bytes).map_err(|_| Skip::BinaryOrEncoding)?;
        if text.bytes().any(|b| matches!(b, 0..=8 | 14..=31 | 127)) {
            return Err(Skip::BinaryOrEncoding);
        }
        if text
            .lines()
            .take(3)
            .any(|line| line.contains("@generated") || line.contains("DO NOT EDIT"))
        {
            return Err(Skip::Generated);
        }
        let digest = mythic_store::content_id(text.as_bytes());
        self.files.insert(path.to_owned(), text);
        Ok(Entry::File {
            digest,
            bytes: len,
            candidate: Candidate::from_name(name),
        })
    }
}
