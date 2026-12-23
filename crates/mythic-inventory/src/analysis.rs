// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
//! Derive relationships only within an immutable set of approved text.
use mythic_store::Snapshot;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

/// Trusted, bounded, in-process code. Return Failed for recoverable errors.
/// An analyzer has no authority to fetch, execute or follow references.
pub trait Analyzer {
    /// Stable name and version of this inference rule.
    fn rule(&self) -> &'static str;
    fn analyze(&self, path: &str, text: &str, links: &mut Links<'_>) -> Outcome;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    NotRequested,
    Unsupported,
    Analyzed,
    Failed,
    InvalidOutput,
    OutputLimit,
}

/// A nonempty UTF-8 byte range in the report's exact path and digest.
#[derive(Debug, PartialEq, Eq)]
pub struct Span {
    pub path: String,
    pub range: Range<usize>,
}

/// Inference only. Both endpoints are validated against this report's capture.
#[derive(Debug, PartialEq, Eq)]
pub struct Relationship {
    pub from: Span,
    pub to: Span,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Findings {
    pub rule: Option<&'static str>,
    pub coverage: BTreeMap<String, Outcome>,
    pub inferred: Vec<Relationship>,
    /// FMT-03 JSON pointers and codes in the validated v0 export.
    pub diagnostics: BTreeMap<String, &'static str>,
}

impl Findings {
    pub(super) fn analyze<'a>(
        sources: impl Iterator<Item = (&'a str, &'a str)>,
        analyzer: Option<&dyn Analyzer>,
        store: Option<&Snapshot>,
    ) -> Self {
        let mut result = Self::default();
        if let Some(store) = store {
            result.inspect(store);
        }
        let sources: BTreeMap<_, _> = sources.collect();
        result.rule = analyzer.map(Analyzer::rule);
        for (&path, &text) in &sources {
            let outcome = match analyzer {
                None => Outcome::NotRequested,
                Some(analyzer) => {
                    let start = result.inferred.len();
                    let mut links = Links {
                        sources: &sources,
                        path,
                        output: &mut result.inferred,
                        error: None,
                    };
                    let status = analyzer.analyze(path, text, &mut links);
                    let status = links.error.unwrap_or(status);
                    if status != Outcome::Analyzed {
                        result.inferred.truncate(start);
                    }
                    status
                }
            };
            result.coverage.insert(path.to_owned(), outcome);
        }
        result
    }

    // Store already rejects conflicting history and caps the export at 256
    // records. Index first so later records can resolve earlier references.
    fn inspect(&mut self, store: &Snapshot) {
        let records = store.records();
        let keys: BTreeSet<_> = records
            .iter()
            .map(|record| (record["id"].as_str(), record["revision"].as_u64()))
            .collect();
        for (i, record) in records.iter().enumerate() {
            if let Some(availability) = record["availability"].as_str() {
                let code = match availability {
                    "available" => "available_evidence",
                    "redacted" => "redacted_evidence",
                    _ => "unavailable_evidence",
                };
                self.diagnostics.insert(format!("/{i}/availability"), code);
            }
            for field in [
                "/subject",
                "/object",
                "/operation",
                "/compensates",
                "/superseded_by",
                "/adoption/reference",
                "/adoption/delegation",
            ] {
                if let Some(target) = record.pointer(field) {
                    let key = (target["id"].as_str(), target["revision"].as_u64());
                    let code = if keys.contains(&key) {
                        "resolved_reference"
                    } else {
                        "unknown_reference"
                    };
                    self.diagnostics.insert(format!("/{i}{field}"), code);
                }
            }
        }
    }
}

/// A per-source transaction. One invalid endpoint discards the entire batch.
pub struct Links<'a> {
    sources: &'a BTreeMap<&'a str, &'a str>,
    path: &'a str,
    output: &'a mut Vec<Relationship>,
    error: Option<Outcome>,
}

impl Links<'_> {
    pub fn text(&self, path: &str) -> Option<&str> {
        self.sources.get(path).copied()
    }

    /// False stops emission. Ignoring a rejection cannot commit partial output.
    #[must_use]
    pub fn infer(&mut self, from: Range<usize>, target: &str, to: Range<usize>) -> bool {
        if self.error.is_some() {
            return false;
        }
        if self.output.len() >= 256 {
            self.error = Some(Outcome::OutputLimit);
            return false;
        }
        if from.is_empty()
            || to.is_empty()
            || self
                .text(self.path)
                .and_then(|s| s.get(from.clone()))
                .is_none()
            || self.text(target).and_then(|s| s.get(to.clone())).is_none()
        {
            self.error = Some(Outcome::InvalidOutput);
            return false;
        }
        self.output.push(Relationship {
            from: Span {
                path: self.path.into(),
                range: from,
            },
            to: Span {
                path: target.into(),
                range: to,
            },
        });
        true
    }
}

/// Lexical example only. Match literal sibling includes, without preprocessing.
pub struct CIncludes;

impl Analyzer for CIncludes {
    fn rule(&self) -> &'static str {
        "c/sibling-include/v1"
    }

    fn analyze(&self, path: &str, text: &str, links: &mut Links<'_>) -> Outcome {
        if !path.ends_with(".c") && !path.ends_with(".h") {
            return Outcome::Unsupported;
        }
        let directory = path.rsplit_once('/').map(|(dir, _)| dir);
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            let start = offset;
            offset += line.len();
            let Some(name) = line
                .trim_end()
                .strip_prefix("#include \"")
                .and_then(|s| s.strip_suffix('"'))
            else {
                continue;
            };
            if name.is_empty() || name.len() > 255 || name.contains(['/', '\\', '"']) {
                continue;
            }
            let target = match directory {
                Some(dir) => format!("{dir}/{name}"),
                None => name.to_owned(),
            };
            if let Some(header) = links.text(&target)
                && !header.is_empty()
                && !links.infer(
                    start..start + line.trim_end().len(),
                    &target,
                    0..header.len(),
                )
            {
                break;
            }
        }
        Outcome::Analyzed
    }
}
