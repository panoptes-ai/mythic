// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Proposal-only interpretations of approved source captures.
mod rules;
pub use rules::{Analysis, Cues, Declarations, Kind, Provider};

use std::collections::BTreeMap;

use mythic_inventory::{Entry, Freshness, Relationship, Report, Span};
use mythic_relationships::{
    Anchor, Author, Basis, Checked, Confidence, Context, Endpoint, Error, Reference, Relation,
    Role, View, annotation_content_id,
};
use serde::Serialize;

/// Exact roles and identities supplied independently by the trusted host.
/// The source cannot choose a portable record, evidence revision or endpoint.
pub struct Binding {
    pub record: Reference,
    pub subject: Endpoint,
    pub object: Endpoint,
    pub evidence: Reference,
}

/// A separately attributed assertion, including on stacks with no local rule.
pub struct Statement {
    pub binding: Binding,
    pub author: Author,
    pub relation: Relation,
    pub confidence: Confidence,
}

#[derive(Serialize)]
struct Annotation {
    record: Reference,
    relation: Relation,
    author: Author,
    confidence: Confidence,
    basis: Basis,
}

/// Only the MAP-05 annotation is serialized. Keep the host's expected
/// endpoints and the digest beside it for independent reconciliation.
#[derive(Serialize)]
#[serde(transparent)]
struct Proposal {
    annotation: Annotation,
    #[serde(skip)]
    subject: Reference,
    #[serde(skip)]
    object: Reference,
    #[serde(skip)]
    digest: String,
}

/// A draft is tied to its original report. Only validation yields usable claims.
pub struct Draft<'a> {
    report: &'a Report,
    scope: &'a str,
    endpoints: BTreeMap<Reference, Role>,
    assertions: Vec<Proposal>,
    unmapped: usize,
}

fn encode(value: &impl Serialize) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(value).map_err(|_| Error::Malformed)
}

impl Analysis {
    /// The host resolves each exact directed pair. Return None for unresolved
    /// cues. No fabricated endpoint, statement or predicate fills a gap.
    pub fn draft<'a>(
        &'a self,
        scope: &'a str,
        mut resolve: impl FnMut(Kind, &Relationship) -> Option<Binding>,
        statements: impl IntoIterator<Item = Statement>,
    ) -> Result<Draft<'a>, Error> {
        if scope.len() != 45 {
            return Err(Error::InvalidReference);
        }
        let report = self.report();
        let rule = report.findings().rule.ok_or(Error::InvalidDerivation)?;
        if rule.len() > 128 {
            return Err(Error::Limit);
        }
        let mut draft = Draft {
            report,
            scope,
            endpoints: BTreeMap::new(),
            assertions: Vec::new(),
            unmapped: 0,
        };
        for (kind, link) in self.cues() {
            let Some(binding) = resolve(kind, link) else {
                draft.unmapped += 1;
                continue;
            };
            let relation = match kind {
                Kind::Owns => Relation::Owns,
                Kind::Flow => Relation::Flow,
            };
            draft.push(
                binding,
                relation,
                Author::Analyzer,
                Confidence::Low,
                Some((rule, link)),
            )?;
        }
        for Statement {
            binding,
            author,
            relation,
            confidence,
        } in statements
        {
            match &author {
                Author::Human(id) | Author::Agent(id) if id.len() == 45 => (),
                _ => return Err(Error::InvalidProvenance),
            }
            if relation == Relation::ObservedFlow {
                return Err(Error::MissingObservation);
            }
            draft.push(binding, relation, author, confidence, None)?;
        }
        Ok(draft)
    }
}

impl Draft<'_> {
    /// Number of source cues the host could not resolve.
    pub fn unmapped(&self) -> usize {
        self.unmapped
    }

    /// Bind the first source of each independently meaningful v0 proposal.
    /// A digest is neither a write permission nor a validated assertion.
    pub fn source_ids(&self) -> impl ExactSizeIterator<Item = (&Reference, &str)> {
        self.assertions
            .iter()
            .map(|a| (&a.annotation.record, a.digest.as_str()))
    }

    fn push(
        &mut self,
        binding: Binding,
        relation: Relation,
        author: Author,
        confidence: Confidence,
        inference: Option<(&str, &Relationship)>,
    ) -> Result<(), Error> {
        let Binding {
            record,
            subject,
            object,
            evidence,
        } = binding;
        if self.assertions.len() >= 256 {
            return Err(Error::Limit);
        }
        for key in [&record, &subject.record, &object.record, &evidence] {
            if key.id.len() != 45 {
                return Err(Error::InvalidReference);
            }
        }
        if self
            .assertions
            .iter()
            .any(|a| a.annotation.record == record)
        {
            return Err(Error::AmbiguousIdentity);
        }
        for endpoint in [&subject, &object] {
            if self
                .endpoints
                .insert(endpoint.record.clone(), endpoint.role)
                .is_some_and(|role| role != endpoint.role)
            {
                return Err(Error::AmbiguousIdentity);
            }
        }
        if self.endpoints.len() > 256 {
            return Err(Error::Limit);
        }
        let basis = match inference {
            None => Basis::Statement(evidence),
            Some((rule, link)) => {
                let anchor = |span: &Span| {
                    let Some(Entry::File { digest, .. }) =
                        self.report.listing().entries.get(&span.path)
                    else {
                        return Err(Error::DanglingAnchor);
                    };
                    Ok(Anchor {
                        evidence: evidence.clone(),
                        path: span.path.clone(),
                        digest: digest.clone(),
                        start: span.range.start,
                        end: span.range.end,
                    })
                };
                Basis::Inference {
                    rule: rule.into(),
                    from: anchor(&link.from)?,
                    to: anchor(&link.to)?,
                }
            }
        };
        let annotation = Annotation {
            record,
            relation,
            author,
            confidence,
            basis,
        };
        let digest = annotation_content_id(&encode(&annotation)?, subject.role, object.role)?;
        self.assertions.push(Proposal {
            annotation,
            subject: subject.record,
            object: object.record,
            digest,
        });
        Ok(())
    }

    /// Rescan and recheck authorization before calling, including after waits.
    /// Keep the host binding stable through use and discard on revocation.
    pub fn validate<'a>(&self, context: &'a Context<'a>) -> Result<Checked<'a>, Error> {
        if !std::ptr::eq(self.report, context.report) || self.scope != context.scope {
            return Err(Error::WrongRevision);
        }
        let revision = self
            .report
            .revision()
            .map_err(|_| Error::UnknownFreshness)?;
        #[derive(Serialize)]
        struct Document<'a> {
            version: u32,
            scope: &'a str,
            generation: u64,
            endpoints: Vec<Endpoint>,
            assertions: &'a [Proposal],
        }
        let bytes = encode(&Document {
            version: 1,
            scope: self.scope,
            generation: revision.generation,
            endpoints: self
                .endpoints
                .iter()
                .map(|(record, &role)| Endpoint {
                    record: record.clone(),
                    role,
                })
                .collect(),
            assertions: &self.assertions,
        })?;
        let checked = context.validate(&bytes, View::Current)?;
        self.check_bindings(context, &checked)?;
        match self.report.freshness(context.project) {
            Freshness::Stale => Err(Error::Stale),
            Freshness::Unknown => Err(Error::UnknownFreshness),
            Freshness::Current => Ok(checked),
        }
    }

    fn check_bindings(&self, context: &Context<'_>, checked: &Checked<'_>) -> Result<(), Error> {
        let mut latest = BTreeMap::new();
        for row in context.records.records() {
            let id = row["id"].as_str().ok_or(Error::InvalidReference)?;
            let revision = row["revision"].as_u64().ok_or(Error::InvalidReference)?;
            let usable = matches!(row["lifecycle"].as_str(), Some("proposed" | "accepted"));
            let entry = latest.entry(id).or_insert((revision, usable));
            if revision > entry.0 {
                *entry = (revision, usable);
            }
        }
        // MAP-05 binds roles into the digest. A different endpoint with
        // the same role must still match the host's independent mapping.
        for (claim, expected) in checked.assertions().zip(&self.assertions) {
            if claim.subject.record != expected.subject || claim.object.record != expected.object {
                return Err(Error::IncompatibleEndpoint);
            }
            if claim.portable["lifecycle"] != "proposed" || claim.portable.get("adoption").is_some()
            {
                return Err(Error::InvalidHistory);
            }
            for key in [claim.record, &expected.subject, &expected.object] {
                if latest.get(key.id.as_str()) != Some(&(u64::from(key.revision), true)) {
                    return Err(Error::Stale);
                }
            }
        }
        Ok(())
    }
}
