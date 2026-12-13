// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Pin the output root and stage by descriptor. Only the final exclusive
//! rename publishes data. Never repair, recursively remove or resume a stage.

use crate::{
    Error::{self, Operational, Rejected},
    MAX_BYTES,
    plan::{FIXTURE, Plan},
};
use rustix::fs::{self, AtFlags, Mode, OFlags, RenameFlags};
use std::{
    fs::File,
    io::{Read, Write},
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};

const PENDING: &str = ".pending";
const ORIGINAL: &str = "original.json";
const RECORDS: &str = "records.json";
const MANIFEST: &str = "manifest.json";
const READ: OFlags = OFlags::RDONLY
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK)
    .union(OFlags::NOCTTY);

pub fn input(path: &Path) -> Result<Vec<u8>, Error> {
    if path.as_os_str().as_encoded_bytes().starts_with(b"-")
        || path.components().any(|part| part == Component::ParentDir)
    {
        return Err(Operational("unsafe_input_path"));
    }
    #[cfg(target_os = "macos")]
    let fd = fs::open(path, READ | OFlags::NOFOLLOW_ANY, Mode::empty())?;
    #[cfg(target_os = "linux")]
    let fd = fs::openat2(
        fs::CWD,
        path,
        READ,
        Mode::empty(),
        fs::ResolveFlags::NO_SYMLINKS,
    )?;
    read(File::from(fd))
}

fn read(file: File) -> Result<Vec<u8>, Error> {
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.nlink() != 1 {
        return Err(Operational("expected_single_link_regular_file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err(Rejected("input_too_large"));
    }
    Ok(bytes)
}

fn member(dir: &File, name: &str) -> Result<Vec<u8>, Error> {
    read(File::from(fs::openat(
        dir,
        name,
        READ | OFlags::NOFOLLOW,
        Mode::empty(),
    )?))
}

// Keep final names disjoint from all private work in progress.
fn check_name(name: &str) -> Result<(), Error> {
    if name.is_empty()
        || name.len() > 128
        || name.starts_with(['.', '-'])
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(Operational("expected_local_name"));
    }
    Ok(())
}

fn directory(parent: &File, name: &str) -> Result<File, Error> {
    let dir = File::from(fs::openat(
        parent,
        name,
        READ | OFlags::DIRECTORY | OFlags::NOFOLLOW,
        Mode::empty(),
    )?);
    check_owner(&dir, 0o077)?;
    Ok(dir)
}

fn check_owner(dir: &File, forbidden: u32) -> Result<(), Error> {
    let info = dir.metadata()?;
    if info.uid() != rustix::process::geteuid().as_raw() || info.mode() & forbidden != 0 {
        return Err(Operational("unsafe_directory"));
    }
    Ok(())
}

fn root() -> Result<File, Error> {
    let dir = File::open(".")?;
    check_owner(&dir, 0o022)?;
    Ok(dir)
}

fn same_entry(parent: &File, name: &str, opened: &File) -> Result<(), Error> {
    let current = fs::statat(parent, name, AtFlags::SYMLINK_NOFOLLOW)?;
    let pinned = fs::fstat(opened)?;
    if (current.st_dev, current.st_ino) != (pinned.st_dev, pinned.st_ino) {
        return Err(Operational("entry_changed"));
    }
    Ok(())
}

fn verify(dir: &File, plan: &Plan) -> Result<(), Error> {
    for entry in fs::Dir::read_from(dir)? {
        match entry?.file_name().to_bytes() {
            b"." | b".." | b"original.json" | b"records.json" | b"manifest.json" => (),
            _ => return Err(Rejected("unexpected_bundle_entry")),
        }
    }
    if member(dir, MANIFEST)? != plan.manifest_bytes()
        || member(dir, ORIGINAL)? != plan.original
        || member(dir, RECORDS)? != plan.records
    {
        return Err(Rejected("bundle_mismatch"));
    }
    Ok(())
}

pub fn recover(name: &str, expected: &str) -> Result<Plan, Error> {
    check_name(name)?;
    let root = root()?;
    let bundle = directory(&root, name)?;
    // Rebuild from the backup. Never interpret filenames or instructions
    // from a potentially corrupt manifest, or trust a self-supplied hash.
    let plan = FIXTURE
        .plan(member(&bundle, ORIGINAL)?)?
        .reviewed(expected)?;
    verify(&bundle, &plan)?;
    same_entry(&root, name, &bundle)?;
    Ok(plan)
}

fn create_dir(parent: &File, name: &str) -> Result<File, Error> {
    fs::mkdirat(parent, name, Mode::RWXU)?;
    directory(parent, name)
}

fn write(dir: &File, name: &str, bytes: &[u8]) -> Result<File, Error> {
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut file = File::from(fs::openat(dir, name, flags, Mode::RUSR | Mode::WUSR)?);
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(file)
}

pub enum Output<'a> {
    Bundle(&'a Plan),
    Original(&'a [u8]),
}

impl Output<'_> {
    fn stage(&self, dir: &File) -> Result<File, Error> {
        match self {
            Self::Bundle(plan) => {
                let bundle = create_dir(dir, PENDING)?;
                write(&bundle, ORIGINAL, &plan.original)?;
                write(&bundle, RECORDS, &plan.records)?;
                write(&bundle, MANIFEST, &plan.manifest_bytes())?;
                fs::fsync(&bundle)?;
                Ok(bundle)
            }
            Self::Original(bytes) => write(dir, PENDING, bytes),
        }
    }

    pub fn publish(&self, name: &str) -> Result<(), Error> {
        let root = root()?;
        let stage = Stage::prepare(&root, name, self)?;
        stage.commit()?;
        // Never delete the destination on an uncertain outcome.
        stage
            .finish()
            .map_err(|_| Operational("publication_uncertain"))
    }
}

// Dropping a stage at any point must leave the original and any committed
// destination alone. Only an empty work directory is eligible for cleanup.
struct Stage<'a> {
    root: &'a File,
    destination: &'a str,
    name: String,
    dir: File,
    pending: File,
    output: &'a Output<'a>,
}

impl<'a> Stage<'a> {
    fn prepare(
        root: &'a File,
        destination: &'a str,
        output: &'a Output<'a>,
    ) -> Result<Self, Error> {
        check_name(destination)?;
        // Avoid generating another copy on an ordinary retry. The exclusive
        // rename below is the actual no-overwrite boundary.
        match fs::statat(root, destination, AtFlags::SYMLINK_NOFOLLOW) {
            Err(rustix::io::Errno::NOENT) => (),
            Ok(_) => return Err(Operational("destination_exists")),
            Err(error) => return Err(error.into()),
        }
        let name = format!(".mythic-stage-{destination}");
        let dir = create_dir(root, &name).map_err(|_| Operational("stage_unavailable"))?;
        let pending = output.stage(&dir)?;
        fs::fsync(&dir)?;
        Ok(Self {
            root,
            destination,
            name,
            dir,
            pending,
            output,
        })
    }

    fn commit(&self) -> Result<(), Error> {
        match self.output {
            Output::Bundle(plan) => verify(&self.pending, plan)?,
            Output::Original(bytes) if member(&self.dir, PENDING)? != *bytes => {
                return Err(Rejected("backup_mismatch"));
            }
            Output::Original(_) => (),
        }
        same_entry(self.root, &self.name, &self.dir)?;
        same_entry(&self.dir, PENDING, &self.pending)?;
        fs::renameat_with(
            &self.dir,
            PENDING,
            self.root,
            self.destination,
            RenameFlags::NOREPLACE,
        )?;
        Ok(())
    }

    fn finish(self) -> Result<(), Error> {
        fs::fsync(&self.dir)?;
        fs::fsync(self.root)?;
        same_entry(self.root, self.destination, &self.pending)?;
        same_entry(self.root, &self.name, &self.dir)?;
        fs::unlinkat(self.root, self.name.as_str(), AtFlags::REMOVEDIR)?;
        fs::fsync(self.root)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn interruption_either_side_of_rename_exposes_only_a_complete_bundle() {
        let dir = tempfile::tempdir().unwrap();
        let root = File::open(dir.path()).unwrap();
        let plan = FIXTURE
            .plan(include_bytes!("../fixtures/fixture-a.json").to_vec())
            .unwrap();
        let output = Output::Bundle(&plan);
        drop(Stage::prepare(&root, "before", &output).unwrap());
        assert!(!dir.path().join("before").exists());
        assert!(Stage::prepare(&root, "before", &output).is_err());

        Stage::prepare(&root, "after", &output)
            .unwrap()
            .commit()
            .unwrap();
        verify(&directory(&root, "after").unwrap(), &plan).unwrap();
        assert!(Stage::prepare(&root, "after", &output).is_err());
    }

    #[test]
    fn replacing_a_verified_file_or_creating_the_target_cannot_win_a_race() {
        let dir = tempfile::tempdir().unwrap();
        let root = File::open(dir.path()).unwrap();
        let output = Output::Original(b"reviewed");
        let stage = Stage::prepare(&root, "substituted", &output).unwrap();
        let path = dir.path().join(&stage.name).join(PENDING);
        fs::remove_file(&path).unwrap();
        fs::write(&path, "reviewed").unwrap();
        assert!(matches!(stage.commit(), Err(Operational("entry_changed"))));
        assert!(!dir.path().join("substituted").exists());

        let stage = Stage::prepare(&root, "occupied", &output).unwrap();
        fs::write(dir.path().join("occupied"), "other writer").unwrap();
        assert!(stage.commit().is_err());
        assert_eq!(
            fs::read(dir.path().join("occupied")).unwrap(),
            b"other writer"
        );
    }
}
