// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Bounded, descriptor-relative capture. Only private, unexposed staging
//! directories are ever populated from a manifest or recursively discarded.
use crate::{Error, Result};
use rustix::fs::{self, AtFlags, FileType, Mode, OFlags};
use std::{
    collections::BTreeMap,
    fs::{File, Metadata},
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
    sync::Arc,
};
use tempfile::TempDir;

const MIB: usize = 1 << 20;
const MAX_ENTRIES: usize = 512;
const READ: OFlags = OFlags::RDONLY
    .union(OFlags::NONBLOCK)
    .union(OFlags::NOCTTY)
    .union(OFlags::CLOEXEC);

#[derive(Clone, Eq, PartialEq)]
pub struct Blob {
    pub bytes: Arc<[u8]>,
    pub executable: bool,
}

pub type Files = BTreeMap<String, Blob>;

pub(crate) fn metadata(path: &str) -> bool {
    path.starts_with(".mythic/")
}

fn validate_name(path: &str) -> Result<()> {
    if let Some(batch) = path.strip_prefix(".mythic/")
        && batch != ".gitignore"
        && !batch
            .strip_suffix(".json")
            .is_some_and(|n| n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(Error::Unsafe);
    }
    if path.len() > 256
        || path.split('/').count() > 12
        || path.split('/').enumerate().any(|(index, name)| {
            name.is_empty()
                || name.ends_with('.')
                || name.ends_with(' ')
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_. ".contains(&c))
                || [".git", ".gitmodules", ".gitattributes"]
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(name))
                || (name.eq_ignore_ascii_case(".mythic") && (index != 0 || name != ".mythic"))
        })
    {
        return Err(Error::Unsafe);
    }
    Ok(())
}

pub(crate) fn validate(files: &Files) -> Result<()> {
    if files.len() > MAX_ENTRIES {
        return Err(Error::Limit);
    }
    let mut total = 0;
    let mut entries = BTreeMap::new();
    for (path, blob) in files {
        validate_name(path)?;
        if blob.bytes.len() > MIB {
            return Err(Error::Limit);
        }
        total += blob.bytes.len();
        if total > 8 * MIB {
            return Err(Error::Limit);
        }
        if path == ".mythic" || (metadata(path) && blob.executable) {
            return Err(Error::Unsafe);
        }
        // Detect file/directory and case aliases before writing on either OS.
        for end in path.match_indices('/').map(|(i, _)| i).chain([path.len()]) {
            let name = &path[..end];
            let key = name.to_ascii_lowercase();
            let entry = (name, end == path.len());
            if entries.insert(key, entry).is_some_and(|old| old != entry) {
                return Err(Error::Conflict);
            }
            if entries.len() > MAX_ENTRIES {
                return Err(Error::Limit);
            }
        }
    }
    Ok(())
}

pub(crate) fn stage(parent: &Path, files: &Files) -> Result<TempDir> {
    stage_with(parent, files, |file, bytes| file.write_all(bytes))
}

fn stage_with(
    parent: &Path,
    files: &Files,
    mut write: impl FnMut(&mut File, &[u8]) -> std::io::Result<()>,
) -> Result<TempDir> {
    validate(files)?;
    let dir = tempfile::Builder::new()
        .prefix("stage-")
        .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
        .tempdir_in(parent)?;
    for (path, blob) in files {
        let dest = dir.path().join(path);
        std::fs::create_dir_all(dest.parent().ok_or(Error::Unsafe)?)?;
        let mut file = File::options()
            .create_new(true)
            .write(true)
            .mode(if blob.executable { 0o700 } else { 0o600 })
            .open(dest)?;
        write(&mut file, &blob.bytes)?;
    }
    Ok(dir)
}

#[derive(PartialEq, Eq)]
struct Stamp {
    device: u64,
    inode: u64,
    mode: u32,
    changed: (i64, i64),
}

fn stamp(info: &Metadata) -> Result<Stamp> {
    if info.uid() != rustix::process::geteuid().as_raw() || info.mode() & 0o7022 != 0 {
        return Err(Error::Unsafe);
    }
    Ok(Stamp {
        device: info.dev(),
        inode: info.ino(),
        mode: info.mode(),
        changed: (info.ctime(), info.ctime_nsec()),
    })
}

pub(crate) struct Root(File);

impl Root {
    pub fn open(path: &Path) -> Result<Self> {
        if !path.is_absolute()
            || path
                .components()
                .any(|p| p == std::path::Component::ParentDir)
        {
            return Err(Error::Unsafe);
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
        stamp(&file.metadata()?)?;
        Ok(Self(file))
    }

    pub fn check(&self, path: &Path) -> Result<()> {
        let pinned = self.0.metadata()?;
        let live = Self::open(path)?.0.metadata()?;
        if (pinned.dev(), pinned.ino()) != (live.dev(), live.ino()) {
            return Err(Error::Stale);
        }
        Ok(())
    }

    pub fn capture(&self) -> Result<Image> {
        let mut image = Image {
            files: Files::new(),
            stamps: BTreeMap::new(),
        };
        walk(&self.0, "", &mut image, &mut (8 * MIB))?;
        validate(&image.files)?;
        Ok(image)
    }
}

#[derive(PartialEq, Eq)]
pub(crate) struct Image {
    pub files: Files,
    stamps: BTreeMap<String, Stamp>,
}

impl Image {
    // Caller holds the host's exclusive writer guard through the last unlink.
    // Delete only enumerated entries, children first. Never recurse on a path.
    pub fn remove(&self, root: &Root, path: &Path) -> Result<()> {
        root.check(path)?;
        for (name, expected) in self.stamps.iter().rev() {
            if name.is_empty() {
                continue;
            }
            let mut parts = name.rsplitn(2, '/');
            let leaf = parts.next().ok_or(Error::Unsafe)?;
            let mut parent = root.0.try_clone()?;
            if let Some(prefix) = parts.next() {
                for component in prefix.split('/') {
                    parent = File::from(fs::openat(
                        &parent,
                        component,
                        READ | OFlags::DIRECTORY | OFlags::NOFOLLOW,
                        Mode::empty(),
                    )?);
                }
            }
            let info = fs::statat(&parent, leaf, AtFlags::SYMLINK_NOFOLLOW)?;
            if (info.st_dev as u64, info.st_ino as u64) != (expected.device, expected.inode) {
                return Err(Error::Stale);
            }
            let flags = if self.files.contains_key(name) {
                AtFlags::empty()
            } else {
                AtFlags::REMOVEDIR
            };
            fs::unlinkat(&parent, leaf, flags)?;
        }
        root.check(path)?;
        std::fs::remove_dir(path)?;
        Ok(())
    }
}

fn walk(dir: &File, prefix: &str, image: &mut Image, remaining: &mut usize) -> Result<()> {
    let before = stamp(&dir.metadata()?)?;
    image.stamps.insert(prefix.to_owned(), before);
    let mut empty = true;
    for entry in fs::Dir::read_from(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_str().map_err(|_| Error::Unsafe)?;
        if matches!(name, "." | "..") {
            continue;
        }
        if image.stamps.len() > MAX_ENTRIES {
            return Err(Error::Limit);
        }
        empty = false;
        let path = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}/{name}")
        };
        validate_name(&path)?;
        let info = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
        let flags = match FileType::from_raw_mode(info.st_mode) {
            FileType::Directory => READ | OFlags::DIRECTORY,
            FileType::RegularFile => READ,
            _ => return Err(Error::Unsafe),
        };
        let file = File::from(fs::openat(
            dir,
            name,
            flags | OFlags::NOFOLLOW,
            Mode::empty(),
        )?);
        let pinned = fs::fstat(&file)?;
        if (info.st_dev, info.st_ino) != (pinned.st_dev, pinned.st_ino) {
            return Err(Error::Stale);
        }
        let meta = file.metadata()?;
        if meta.is_dir() {
            walk(&file, &path, image, remaining)?;
            continue;
        }
        if !meta.is_file() || meta.nlink() != 1 {
            return Err(Error::Unsafe);
        }
        let before = stamp(&meta)?;
        let limit = MIB.min(*remaining);
        if meta.len() > limit as u64 {
            return Err(Error::Limit);
        }
        let mut bytes = Vec::new();
        (&file).take(limit as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 != meta.len() || before != stamp(&file.metadata()?)? {
            return Err(Error::Stale);
        }
        *remaining -= bytes.len();
        image.stamps.insert(path.clone(), before);
        image.files.insert(
            path,
            Blob {
                bytes: bytes.into(),
                executable: meta.mode() & 0o100 != 0,
            },
        );
    }
    if empty && !prefix.is_empty() {
        return Err(Error::Unsafe);
    }
    if image.stamps.get(prefix) != Some(&stamp(&dir.metadata()?)?) {
        return Err(Error::Stale);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn interrupted_cleanup_stops_at_a_replaced_entry() {
        let parent = tempfile::tempdir().unwrap();
        let path = parent.path().canonicalize().unwrap().join("workspace");
        std::fs::create_dir(&path).unwrap();
        let first = path.join("z");
        let second = path.join("a");
        std::fs::write(&first, b"owned").unwrap();
        std::fs::write(&second, b"owned").unwrap();
        let root = Root::open(&path).unwrap();
        let expected = root.capture().unwrap();
        std::fs::rename(&second, parent.path().join("moved")).unwrap();
        std::fs::write(&second, b"user").unwrap();
        assert_eq!(expected.remove(&root, &path), Err(Error::Stale));
        assert!(!first.exists());
        assert_eq!(std::fs::read(second).unwrap(), b"user");
    }

    #[test]
    fn full_disk_during_copy_discards_only_private_staging() {
        let parent = tempfile::tempdir().unwrap();
        let user = parent.path().join("user");
        std::fs::write(&user, b"dirty").unwrap();
        let files = Files::from([(
            "user".into(),
            Blob {
                bytes: Arc::from(&b"changed"[..]),
                executable: false,
            },
        )]);
        let result = stage_with(parent.path(), &files, |file, _| {
            file.write_all(b"partial")?;
            Err(ErrorKind::StorageFull.into())
        });
        assert_eq!(result.unwrap_err(), Error::Io(ErrorKind::StorageFull));
        assert_eq!(std::fs::read(&user).unwrap(), b"dirty");
        assert_eq!(parent.path().read_dir().unwrap().count(), 1);
    }
}
