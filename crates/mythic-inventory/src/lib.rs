// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Read-only, blocking inventory of host-approved files on macOS and Linux.
//! Discovery, capture and analysis require no repository code or provider.

mod analysis;
mod discovery;

pub use analysis::{Analyzer, CIncludes, Findings, Links, Outcome, Relationship, Span};
use discovery::Root;
use mythic_watch::{Analysis, GitState, Invalidator, Observer, Snapshot};
use std::{collections::BTreeMap, path::Path, sync::Arc};

/// Independent of permission to enumerate or read project sources.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Metadata {
    Skip,
    GitAndStore,
}

/// A listing includes child names and file types. Only Read allows file contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    List,
    Read,
}

/// Reasons intentionally omit system messages, hidden names and file contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Skip {
    Private,
    UnsafeName,
    Alias,
    LinkOrSpecial,
    Permissions,
    Denied,
    Unreadable,
    Changed,
    Generated,
    BinaryOrEncoding,
    TooLarge,
    ByteLimit,
    DepthLimit,
    EntryLimit,
}

/// A filename heuristic, never evidence that a project builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Candidate {
    Source,
    Build,
    Config,
}

impl Candidate {
    fn from_name(name: &str) -> Self {
        match name {
            "Cargo.toml" | "Makefile" | "CMakeLists.txt" | "package.json" | "go.mod"
            | "pyproject.toml" | "build.gradle" | "pom.xml" | "BUILD" | "Dockerfile" => Self::Build,
            _ => match name.rsplit_once('.') {
                Some((_, "toml" | "yaml" | "yml" | "json" | "ini" | "cfg")) => Self::Config,
                _ => Self::Source,
            },
        }
    }
}

/// Observed facts are keyed by exact relative path in one capture.
#[derive(Debug, PartialEq, Eq)]
pub enum Entry {
    Directory,
    File {
        digest: String,
        bytes: usize,
        candidate: Candidate,
    },
    Skipped(Skip),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Listing {
    pub entries: BTreeMap<String, Entry>,
    /// Counts for withheld names and scan interruptions. EntryLimit counts
    /// truncations, since the number of remaining names is unknown.
    pub omissions: BTreeMap<Skip, usize>,
}

impl Listing {
    fn paths(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().filter_map(|(path, entry)| {
            matches!(entry, Entry::File { .. }).then_some(path.as_str())
        })
    }
}

/// An approval session. Discard it and pending work on revocation.
/// Run scans on a blocking worker with stable authority throughout the call.
pub struct Project {
    root: Root,
    metadata: Metadata,
    observer: Option<Observer>,
    listing: Option<Arc<Listing>>,
}

impl Project {
    /// Host approval covers the exact absolute root and selected metadata.
    pub fn open(root: &Path, metadata: Metadata) -> Result<Self, Skip> {
        Ok(Self {
            root: Root::open(root)?,
            metadata,
            observer: None,
            listing: None,
        })
    }

    /// Forward change or event loss immediately. Refresh the handle after
    /// scanning, as changed source scope requires a new observer.
    pub fn invalidator(&self) -> Option<Invalidator> {
        self.observer.as_ref().map(Observer::invalidator)
    }

    /// The host decides on each exact relative path. The root is "".
    /// Approval to read allows repeat observation during this scan only.
    pub fn scan(&mut self, approve: impl FnMut(&str, Access) -> bool) -> Result<Capture, Skip> {
        // A failed or interrupted scan must fence every earlier report.
        let previous = self.listing.take();
        let observer = self.observer.take();
        let (listing, files) = self.root.discover(approve)?;
        if previous
            .as_ref()
            .is_some_and(|prior| prior.paths().eq(listing.paths()))
        {
            self.observer = observer;
        }
        let listing = match previous {
            Some(old) if *old == listing => old,
            _ => Arc::new(listing),
        };
        let data = match self.observe(&files) {
            Ok(snapshot) => Data::Observed(snapshot),
            Err(reason) => Data::Local {
                files,
                reason: Arc::new(reason),
            },
        };
        if let Err(error) = self.root.check() {
            self.observer = None;
            return Err(error);
        }
        self.listing = Some(Arc::clone(&listing));
        Ok(Capture { listing, data })
    }

    // Local evidence is captured first. Never fall back to a second opener
    // after the observer refuses a path or fails to establish stability.
    fn observe(&mut self, files: &BTreeMap<String, String>) -> Result<Snapshot, Limit> {
        if self.metadata == Metadata::Skip {
            return Err(Limit::MetadataExcluded);
        }
        if !(1..=64).contains(&files.len()) {
            return Err(Limit::SourceCount);
        }
        let observer = match &mut self.observer {
            Some(observer) => observer,
            slot => {
                let paths: Vec<_> = files.keys().map(String::as_str).collect();
                slot.insert(Observer::open(&self.root.path, &paths).map_err(Limit::Observer)?)
            }
        };
        let snapshot = observer.rescan().map_err(Limit::Observer)?.observed;
        if files.len() != snapshot.sources().len()
            || files.iter().any(|(path, text)| {
                snapshot
                    .sources()
                    .get(path)
                    .is_none_or(|source| source.bytes != text.as_bytes())
            })
        {
            observer.invalidator().invalidate();
            return Err(Limit::Changed);
        }
        Ok(snapshot)
    }
}

/// Why the captured bytes have no confirmed checkout revision.
#[derive(Debug, PartialEq, Eq)]
pub enum Limit {
    MetadataExcluded,
    SourceCount,
    Observer(mythic_watch::Error),
    Changed,
}

enum Data {
    Local {
        files: BTreeMap<String, String>,
        reason: Arc<Limit>,
    },
    Observed(Snapshot),
}

/// Immutable worker input. Reuse it for baseline and deeper analysis.
pub struct Capture {
    listing: Arc<Listing>,
    data: Data,
}

impl Capture {
    pub fn listing(&self) -> &Listing {
        &self.listing
    }

    pub fn limit(&self) -> Option<&Limit> {
        match &self.data {
            Data::Local { reason, .. } => Some(reason),
            Data::Observed(_) => None,
        }
    }

    /// No I/O. Only trusted in-process analyzers may receive captured text.
    pub fn analyze(&self, analyzer: Option<&dyn Analyzer>) -> Report {
        let result = match &self.data {
            Data::Local { files, reason } => ResultData::Local(
                Findings::analyze(
                    files
                        .iter()
                        .map(|(path, text)| (path.as_str(), text.as_str())),
                    analyzer,
                    None,
                ),
                Arc::clone(reason),
            ),
            Data::Observed(snapshot) => ResultData::Observed(snapshot.clone().analyze(|input| {
                let sources = input.sources().iter().filter_map(|(path, source)| {
                    // Only byte-for-byte matches to validated local UTF-8 can reach here.
                    Some((path.as_str(), str::from_utf8(&source.bytes).ok()?))
                });
                Findings::analyze(sources, analyzer, Some(input.store()))
            })),
        };
        Report {
            listing: Arc::clone(&self.listing),
            result,
        }
    }
}

enum ResultData {
    Observed(Analysis<Findings>),
    Local(Findings, Arc<Limit>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    Current,
    Stale,
    Unknown,
}

/// A generation is scoped to its observer. Never reconcile by number or digest alone.
pub struct Revision<'a> {
    pub git: &'a GitState,
    pub store: mythic_store::SnapshotId,
    pub generation: u64,
}

/// Keep findings, their listing and revision together, even after an edit.
pub struct Report {
    listing: Arc<Listing>,
    result: ResultData,
}

impl Report {
    pub fn listing(&self) -> &Listing {
        &self.listing
    }

    pub fn findings(&self) -> &Findings {
        match &self.result {
            ResultData::Local(findings, _) => findings,
            ResultData::Observed(analysis) => analysis.value(),
        }
    }

    /// Historical revision, or the reason observation was unavailable.
    pub fn revision(&self) -> Result<Revision<'_>, &Limit> {
        let snapshot = match &self.result {
            ResultData::Local(_, reason) => return Err(reason),
            ResultData::Observed(analysis) => analysis.snapshot(),
        };
        Ok(Revision {
            git: snapshot.git(),
            store: snapshot.store().id(),
            generation: snapshot.generation(),
        })
    }

    /// Poll again before relying on a delayed result. No I/O here.
    pub fn freshness(&self, project: &Project) -> Freshness {
        let (ResultData::Observed(analysis), Some(observer), Some(listing)) =
            (&self.result, &project.observer, &project.listing)
        else {
            return Freshness::Unknown;
        };
        if Arc::ptr_eq(&self.listing, listing) && analysis.is_current(observer) {
            Freshness::Current
        } else if observer.current().is_some() {
            Freshness::Stale
        } else {
            Freshness::Unknown
        }
    }
}
