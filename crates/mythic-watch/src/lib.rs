// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Blocking, read-only observation of an explicit set of local sources.
//! Poll from a worker and forward change or loss notifications to [Invalidator].
//! Only a stable scan may issue a current [Snapshot]. See README.md for limits.

mod checkout;

use checkout::{Checkout, Stamp};
use mythic_store::Store;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    fs::File,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

/// No filesystem paths, record contents or system diagnostics cross this boundary.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnsafePath,
    UnsupportedGit,
    Limit,
    Io,
    Store(mythic_store::Error),
    ChangedDuringScan,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

/// Local ref (absent for detached HEAD), declared object name and raw index digest.
/// No object resolution, index interpretation or Git execution.
#[derive(Debug, PartialEq, Eq)]
pub struct GitState {
    pub reference: Option<String>,
    pub commit: String,
    pub index_digest: String,
}

/// Exact input for analysis, independent of subsequent filesystem changes.
pub struct Source {
    stamp: Stamp,
    pub digest: String,
    pub executable: bool,
    pub bytes: Vec<u8>,
}

impl Source {
    fn matches(&self, other: &Self) -> bool {
        self.stamp.id == other.stamp.id
            && self.digest == other.digest
            && self.executable == other.executable
    }
}

struct Inputs {
    git: GitState,
    store: mythic_store::Snapshot,
    sources: BTreeMap<String, Source>,
}

impl Inputs {
    fn matches(&self, other: &Self) -> bool {
        self.git == other.git
            && self.store.id() == other.store.id()
            && self.sources.len() == other.sources.len()
            && self
                .sources
                .iter()
                .all(|(path, source)| other.sources.get(path).is_some_and(|s| s.matches(source)))
    }
}

/// Immutable identity and request for one observer generation. Clones share
/// bytes. Equality requires the same observation, even across identical checkouts.
#[derive(Clone)]
pub struct Snapshot {
    generation: u64,
    inputs: Arc<Inputs>,
}

impl PartialEq for Snapshot {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inputs, &other.inputs)
    }
}

impl Eq for Snapshot {}

impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Snapshot")
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

impl Snapshot {
    /// Monotonic within this observer only. Compare snapshots, never numbers alone.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn git(&self) -> &GitState {
        &self.inputs.git
    }

    pub fn store(&self) -> &mythic_store::Snapshot {
        &self.inputs.store
    }

    /// Present files among the approved paths. An absent file has no entry.
    pub fn sources(&self) -> &BTreeMap<String, Source> {
        &self.inputs.sources
    }

    /// Run against captured bytes. Completing late cannot change the input identity.
    pub fn analyze<T>(self, work: impl FnOnce(&Self) -> T) -> Analysis<T> {
        let value = work(&self);
        Analysis {
            snapshot: self,
            value,
        }
    }
}

/// Historical evidence. Check freshness again at the point of use.
pub struct Analysis<T> {
    snapshot: Snapshot,
    value: T,
}

impl<T> Analysis<T> {
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn is_current(&self, observer: &Observer) -> bool {
        observer.current() == Some(&self.snapshot)
    }
}

/// Only an unchanged digest and the same pinned file can verify a move.
#[derive(Debug, PartialEq, Eq)]
pub enum Rename {
    Verified {
        from: String,
        to: String,
    },
    Ambiguous {
        from: String,
        candidates: Vec<String>,
    },
}

/// Both endpoints remain inspectable, including Git, index and store revisions.
#[derive(Debug)]
pub struct Update {
    pub previous: Option<Snapshot>,
    pub observed: Snapshot,
    pub changed_paths: Vec<String>,
    pub renames: Vec<Rename>,
}

impl Update {
    fn between(previous: Option<Snapshot>, observed: Snapshot, paths: &BTreeSet<String>) -> Self {
        let empty = BTreeMap::new();
        let before = previous.as_ref().map_or(&empty, Snapshot::sources);
        let after = observed.sources();
        let mut changed_paths = Vec::new();
        let mut renames = Vec::new();
        for path in paths {
            let old = before.get(path);
            let new = after.get(path);
            match (old, new) {
                (None, None) => continue,
                (Some(a), Some(b)) if a.matches(b) => continue,
                _ => changed_paths.push(path.clone()),
            }
            if let Some(source) = old
                && new.is_none_or(|s| s.stamp.id != source.stamp.id)
                && let Some(rename) = source.movement(path, before, after)
            {
                renames.push(rename);
            }
        }
        Self {
            previous,
            observed,
            changed_paths,
            renames,
        }
    }
}

impl Source {
    fn movement(
        &self,
        from: &str,
        before: &BTreeMap<String, Source>,
        after: &BTreeMap<String, Source>,
    ) -> Option<Rename> {
        let mut candidates = Vec::new();
        for (path, source) in after {
            if path == from || source.digest != self.digest {
                continue;
            }
            if source.stamp.id == self.stamp.id {
                return Some(Rename::Verified {
                    from: from.into(),
                    to: path.clone(),
                });
            }
            if before
                .get(path)
                .is_none_or(|prior| prior.stamp.id != source.stamp.id)
            {
                candidates.push(path.clone());
            }
        }
        (!candidates.is_empty()).then(|| Rename::Ambiguous {
            from: from.into(),
            candidates,
        })
    }
}

/// One coalescing bit. A change, missed sequence or overflow all require
/// exactly the same full reconciliation. No paths are accepted from events.
#[derive(Clone, Default)]
pub struct Invalidator(Arc<AtomicBool>);

impl Invalidator {
    pub fn invalidate(&self) {
        self.0.store(true, Ordering::Release);
    }

    fn pending(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

pub struct Observer {
    checkout: Checkout,
    paths: BTreeSet<String>,
    invalidator: Invalidator,
    last: Option<Snapshot>,
    // Keep previous inodes alive until comparison, never in historical results.
    pins: Vec<File>,
    stable: bool,
}

impl Observer {
    /// The host approves a stable absolute root, its Git and v0 metadata, and
    /// each exact relative source path. No discovery through record references.
    pub fn open(root: &Path, paths: &[&str]) -> Result<Self, Error> {
        if paths.is_empty() || paths.len() > 64 {
            return Err(Error::Limit);
        }
        let mut approved = BTreeSet::new();
        for path in paths {
            if !checkout::valid_source(path) || !approved.insert((*path).to_owned()) {
                return Err(Error::UnsafePath);
            }
        }
        Ok(Self {
            checkout: Checkout::open(root)?,
            paths: approved,
            invalidator: Invalidator::default(),
            last: None,
            pins: Vec::new(),
            stable: false,
        })
    }

    pub fn invalidator(&self) -> Invalidator {
        self.invalidator.clone()
    }

    /// None means unknown until a successful scan. No I/O.
    pub fn current(&self) -> Option<&Snapshot> {
        self.last
            .as_ref()
            .filter(|_| self.stable && !self.invalidator.pending())
    }

    /// Call periodically even without notifications, and before using delayed
    /// evidence. Two complete passes, no retry loop. Errors leave freshness unknown.
    pub fn rescan(&mut self) -> Result<Update, Error> {
        self.begin_scan()?.finish()
    }

    /// Split a rescan at the verification boundary. Dropping it fails closed.
    pub fn begin_scan(&mut self) -> Result<Scan<'_>, Error> {
        let dirty = self.invalidator.0.swap(false, Ordering::AcqRel);
        let interrupted = dirty || !self.stable;
        self.stable = false;
        self.checkout.check()?;
        let store = Store::open(&self.checkout.path).map_err(Error::Store)?;
        let first = self.checkout.read(&self.paths, &store)?;
        Ok(Scan {
            observer: self,
            store,
            first,
            interrupted,
        })
    }
}

/// A first pass is never suitable for analysis.
pub struct Scan<'a> {
    observer: &'a mut Observer,
    store: Store,
    first: checkout::Pass,
    interrupted: bool,
}

impl Scan<'_> {
    pub fn finish(self) -> Result<Update, Error> {
        let observer = self.observer;
        let second = observer.checkout.read(&observer.paths, &self.store)?;
        if !self.first.agrees(&second) {
            return Err(Error::ChangedDuringScan);
        }
        observer.checkout.verify_sources(&observer.paths, &second)?;
        if observer.invalidator.pending() {
            return Err(Error::ChangedDuringScan);
        }
        let previous = &observer.last;
        if !self.interrupted
            && let Some(last) = previous
            && last.inputs.matches(&second.inputs)
        {
            observer.stable = true;
            return Ok(Update {
                previous: Some(last.clone()),
                observed: last.clone(),
                changed_paths: Vec::new(),
                renames: Vec::new(),
            });
        }
        let generation = previous
            .as_ref()
            .map_or(0, Snapshot::generation)
            .checked_add(1)
            .ok_or(Error::Limit)?;
        let observed = Snapshot {
            generation,
            inputs: Arc::new(second.inputs),
        };
        let update = Update::between(
            observer.last.replace(observed.clone()),
            observed,
            &observer.paths,
        );
        observer.pins = second.pins;
        observer.stable = true;
        Ok(update)
    }
}
