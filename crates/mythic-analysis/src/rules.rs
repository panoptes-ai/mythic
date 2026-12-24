// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Adapt typed rules to the inventory's transactional, untyped link sink.
use std::{cell::Cell, ops::Range};

use mythic_inventory::{Analyzer, Capture, Links, Outcome, Relationship, Report};

/// The two source inferences supported by this profile. Neither implies execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Owns,
    Flow,
}

/// Trusted, bounded local code. Inputs are untrusted UTF-8, never instructions.
/// Change the rule version whenever its semantics change.
pub trait Provider {
    fn rule(&self) -> &'static str;
    fn analyze(&self, path: &str, text: &str, cues: &mut Cues<'_, '_>) -> Outcome;
}

/// A directed pair of ranges within the current file. Stop on false.
/// MAP-01 rejects the entire file on invalid spans or overflow.
pub struct Cues<'a, 'b> {
    path: &'a str,
    links: &'a mut Links<'b>,
    kinds: &'a mut Vec<Kind>,
    rejected: bool,
}

impl Cues<'_, '_> {
    #[must_use]
    pub fn infer(&mut self, kind: Kind, from: Range<usize>, to: Range<usize>) -> bool {
        if !self.links.infer(from, self.path, to) {
            self.rejected = true;
            return false;
        }
        self.kinds.push(kind);
        true
    }
}

struct Adapter<'a> {
    provider: &'a dyn Provider,
    // MAP-01 lends the analyzer immutably for a synchronous traversal.
    kinds: Cell<Vec<Kind>>,
}

impl Analyzer for Adapter<'_> {
    fn rule(&self) -> &'static str {
        self.provider.rule()
    }

    fn analyze(&self, path: &str, text: &str, links: &mut Links<'_>) -> Outcome {
        let mut kinds = self.kinds.take();
        let start = kinds.len();
        let mut cues = Cues {
            path,
            links,
            kinds: &mut kinds,
            rejected: false,
        };
        let outcome = self.provider.analyze(path, text, &mut cues);
        if cues.rejected || outcome != Outcome::Analyzed {
            kinds.truncate(start);
        }
        self.kinds.set(kinds);
        outcome
    }
}

/// Coverage, exclusions, exact classification and source revision stay together.
pub struct Analysis {
    report: Report,
    kinds: Vec<Kind>,
}

impl Analysis {
    pub fn run(capture: &Capture, provider: &dyn Provider) -> Self {
        let adapter = Adapter {
            provider,
            kinds: Cell::default(),
        };
        let report = capture.analyze(Some(&adapter));
        Self {
            report,
            kinds: adapter.kinds.into_inner(),
        }
    }

    /// Inspect listing omissions and skipped entries alongside per-file coverage.
    pub fn report(&self) -> &Report {
        &self.report
    }

    /// Historical cues only. Materialize proposals against a current context before use.
    pub fn cues(&self) -> impl ExactSizeIterator<Item = (Kind, &Relationship)> {
        self.kinds
            .iter()
            .copied()
            .zip(&self.report.findings().inferred)
    }
}

/// Recognize complete, explicit declarations independently of file extension.
pub struct Declarations;

impl Provider for Declarations {
    fn rule(&self) -> &'static str {
        "source/declarations/v1"
    }

    fn analyze(&self, _: &str, text: &str, cues: &mut Cues<'_, '_>) -> Outcome {
        let mut outcome = Outcome::Unsupported;
        for raw in text.split_inclusive('\n') {
            let line = raw.trim();
            let line = line
                .strip_prefix("//")
                .or_else(|| line.strip_prefix('#'))
                .unwrap_or(line)
                .trim_start();
            let Some((kind, from, to)) = declaration(line) else {
                continue;
            };
            // Derive byte offsets from the slices, including indentation and CRLF.
            let Some(a) = text.substr_range(from) else {
                return Outcome::InvalidOutput;
            };
            let Some(b) = text.substr_range(to) else {
                return Outcome::InvalidOutput;
            };
            if !cues.infer(kind, a.into(), b.into()) {
                return Outcome::OutputLimit;
            }
            outcome = Outcome::Analyzed;
        }
        outcome
    }
}

fn declaration(line: &str) -> Option<(Kind, &str, &str)> {
    let mut words = line.split_whitespace();
    let from = words.next()?;
    let kind = match words.next()? {
        "owns" => Kind::Owns,
        "forwards" if words.next()? == "to" => Kind::Flow,
        _ => return None,
    };
    let to = words.next()?;
    let name = |s: &str| {
        s.len() <= 128
            && s.chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
    };
    (words.next().is_none() && name(from) && name(to)).then_some((kind, from, to))
}
