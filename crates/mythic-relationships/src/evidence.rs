// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Check only caller-supplied bytes. Opaque v0 references never select inputs.
use crate::{
    Anchor, Annotation, Author, Basis, Context, Document, Error, Input, InputKind, Reference,
    Relation, View, validate::Records,
};
use mythic_inventory::{Entry, Freshness, Span};
use mythic_store::content_id;
use std::collections::BTreeMap;

fn current(freshness: Freshness) -> Result<(), Error> {
    match freshness {
        Freshness::Current => Ok(()),
        Freshness::Stale => Err(Error::Stale),
        Freshness::Unknown => Err(Error::UnknownFreshness),
    }
}

impl Context<'_> {
    pub(super) fn check_revision(&self, doc: &Document, view: View) -> Result<(), Error> {
        let revision = self
            .report
            .revision()
            .map_err(|_| Error::UnknownFreshness)?;
        if doc.scope != self.scope
            || revision.generation != doc.generation
            || revision.store != self.records.id()
        {
            return Err(Error::WrongRevision);
        }
        if view == View::Current {
            current(self.report.freshness(self.project))?;
        }
        Ok(())
    }
}

pub(super) struct Evidence<'a> {
    context: &'a Context<'a>,
    inputs: BTreeMap<&'a Reference, Material<'a>>,
    view: View,
}

struct Material<'a> {
    input: &'a Input<'a>,
    digest: String,
    source: Option<&'a str>,
}

impl<'a> Evidence<'a> {
    pub(super) fn new(context: &'a Context<'a>, view: View) -> Result<Self, Error> {
        if context.inputs.len() > 256 {
            return Err(Error::Limit);
        }
        // Charge and hash each input once, even for heavily reused evidence.
        let mut remaining: usize = 8 << 20;
        let mut inputs = BTreeMap::new();
        for input in context.inputs {
            if input.bytes.len() > 1 << 20 {
                return Err(Error::Limit);
            }
            remaining = remaining
                .checked_sub(input.bytes.len())
                .ok_or(Error::Limit)?;
            input.evidence.check()?;
            let source = match input.kind {
                InputKind::Source { path } => {
                    if path.len() > 512 {
                        return Err(Error::Limit);
                    }
                    Some(str::from_utf8(input.bytes).map_err(|_| Error::InvalidRange)?)
                }
                _ => None,
            };
            let material = Material {
                input,
                digest: content_id(input.bytes),
                source,
            };
            if inputs.insert(&input.evidence, material).is_some() {
                return Err(Error::AmbiguousIdentity);
            }
        }
        Ok(Self {
            context,
            inputs,
            view,
        })
    }

    fn resolve(&self, records: &Records<'_>, key: &Reference) -> Result<&Material<'a>, Error> {
        let record = records.resolve(key, "evidence")?;
        match record["availability"].as_str() {
            Some("redacted") => return Err(Error::Redacted),
            Some("available") => (),
            _ => return Err(Error::Unavailable),
        }
        let material = self.inputs.get(key).ok_or(Error::Unavailable)?;
        if material.input.bytes.is_empty() {
            return Err(Error::Unavailable);
        }
        if self.view == View::Current {
            current(material.input.freshness)?;
            if records.has_newer(key)
                || matches!(
                    record["lifecycle"].as_str(),
                    Some("rejected" | "superseded")
                )
            {
                return Err(Error::Stale);
            }
        }
        if record["content_id"] != material.digest {
            return Err(Error::DigestMismatch);
        }
        if matches!(material.input.kind, InputKind::Observation { .. })
            && (record["classification"] != "explicit"
                || !matches!(
                    record["verification"].as_str(),
                    Some("observed" | "verified")
                ))
        {
            return Err(Error::MissingObservation);
        }
        Ok(material)
    }

    fn anchor(&self, records: &Records<'_>, anchor: &Anchor) -> Result<(), Error> {
        let material = self.resolve(records, &anchor.evidence)?;
        let InputKind::Source { path } = material.input.kind else {
            return Err(Error::DanglingAnchor);
        };
        if anchor.path != path {
            return Err(Error::DanglingAnchor);
        }
        let Some(Entry::File { digest, bytes, .. }) =
            self.context.report.listing().entries.get(path)
        else {
            return Err(Error::DanglingAnchor);
        };
        let text = material.source.ok_or(Error::DanglingAnchor)?;
        if *digest != material.digest || *digest != anchor.digest || *bytes != text.len() {
            return Err(Error::DigestMismatch);
        }
        if anchor.start >= anchor.end || text.get(anchor.start..anchor.end).is_none() {
            return Err(Error::InvalidRange);
        }
        Ok(())
    }

    pub(super) fn check(&self, records: &Records<'_>, a: &Annotation) -> Result<(), Error> {
        match (&a.relation, &a.basis) {
            (Relation::ObservedFlow, Basis::Observation(key)) => {
                let kind = &self.resolve(records, key)?.input.kind;
                if !matches!(kind, InputKind::Observation { assertion } if assertion == &a.record) {
                    return Err(Error::MissingObservation);
                }
            }
            (Relation::ObservedFlow, _) => return Err(Error::MissingObservation),
            (_, Basis::Observation(_)) => return Err(Error::InvalidProvenance),
            (_, Basis::Statement(key)) => {
                if !matches!(self.resolve(records, key)?.input.kind, InputKind::Statement) {
                    return Err(Error::InvalidProvenance);
                }
            }
            (Relation::Decides, Basis::Inference { .. }) => return Err(Error::InvalidDerivation),
            (_, Basis::Inference { rule, from, to }) => {
                self.anchor(records, from)?;
                self.anchor(records, to)?;
                let findings = self.context.report.findings();
                if findings.rule != Some(rule)
                    || !versioned(rule)
                    || !findings
                        .inferred
                        .iter()
                        .any(|link| from.matches(&link.from) && to.matches(&link.to))
                {
                    return Err(Error::InvalidDerivation);
                }
            }
        }
        if a.author == Author::Analyzer && !matches!(a.basis, Basis::Inference { .. }) {
            return Err(Error::InvalidProvenance);
        }
        Ok(())
    }
}

impl Anchor {
    fn matches(&self, span: &Span) -> bool {
        self.path == span.path && self.start == span.range.start && self.end == span.range.end
    }
}

fn versioned(rule: &str) -> bool {
    rule.len() <= 128
        && rule.rsplit_once("/v").is_some_and(|(name, version)| {
            !name.trim().is_empty()
                && !version.is_empty()
                && version.bytes().all(|b| b.is_ascii_digit())
        })
}
