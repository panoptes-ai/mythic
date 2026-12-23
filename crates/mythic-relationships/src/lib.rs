// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Semantic architecture annotations over a validated v0 snapshot.
//!
//! [Context::validate] checks a versioned document against host-approved
//! evidence. Only a [Checked] document can be encoded. No I/O, adoption,
//! runtime correlation or permission decisions occur here.

mod evidence;
mod validate;
pub use validate::annotation_content_id;

use mythic_inventory::{Freshness, Project, Report};
use mythic_store::Snapshot;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// An exact v0 reference. Resolution always checks both fields.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub id: String,
    pub revision: u32,
}

/// Domain role of one responsibility or decision record.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Component,
    Application,
    System,
    Concern,
    Interface,
    Decision,
}

/// Directed from the backing relationship's subject to its object.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Owns,
    Flow,
    ObservedFlow,
    Exposes,
    Decides,
    PartOf,
}

/// Claimed attribution, independent of adoption or authority.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    Human(String),
    Agent(String),
    Analyzer,
}

/// Author's assessment. No level upgrades inference to observation.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

/// One half-open MAP-01 byte span, with its exact source evidence.
#[derive(PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub evidence: Reference,
    pub path: String,
    pub digest: String,
    pub start: usize,
    pub end: usize,
}

/// The evidence required for a statement, a MAP-01 link or a runtime flow.
#[derive(PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Basis {
    Statement(Reference),
    Inference {
        rule: String,
        from: Anchor,
        to: Anchor,
    },
    Observation(Reference),
}

/// A challenge never changes the target's lifecycle.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Challenge {
    CompetesWith(Reference),
    Corrects(Reference),
}

/// Domain interpretation of one exact portable endpoint.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    pub record: Reference,
    pub role: Role,
}

#[derive(PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Annotation {
    record: Reference,
    relation: Relation,
    author: Author,
    confidence: Confidence,
    basis: Basis,
    #[serde(skip_serializing_if = "Option::is_none")]
    challenge: Option<Challenge>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    scope: String,
    generation: u64,
    endpoints: Vec<Endpoint>,
    assertions: Vec<Annotation>,
}

/// Trusted host binding, supplied independently of imported annotations.
/// Observation correlation belongs to MAP-06 and covers one exact assertion.
pub enum InputKind<'a> {
    Source { path: &'a str },
    Statement,
    Observation { assertion: Reference },
}

/// Bytes cleared for this inspection only. Retain original inputs for history.
pub struct Input<'a> {
    pub evidence: Reference,
    pub kind: InputKind<'a>,
    pub bytes: &'a [u8],
    pub freshness: Freshness,
}

/// The trusted host binds a unique scope UUID to one project, observer
/// and listing. Rotate it even if the next observer reuses a generation.
pub struct Context<'a> {
    pub scope: &'a str,
    pub project: &'a Project,
    pub report: &'a Report,
    pub records: &'a Snapshot,
    pub inputs: &'a [Input<'a>],
}

/// Requested by the caller. The document cannot select historical validation.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum View {
    Current,
    Historical,
}

/// One validated annotation plus the original v0 relationship. Inspect its
/// classification, lifecycle, adoption and superseded_by as recorded claims.
pub struct Assertion<'a> {
    pub record: &'a Reference,
    pub portable: &'a Value,
    pub subject: &'a Endpoint,
    pub object: &'a Endpoint,
    pub relation: Relation,
    pub author: &'a Author,
    pub confidence: Confidence,
    pub basis: &'a Basis,
    pub challenge: Option<&'a Challenge>,
}

/// A local result at one inspection revision. Revalidate after waits.
pub struct Checked<'a> {
    context: &'a Context<'a>,
    view: View,
    document: Document,
    bindings: Vec<validate::Binding<'a>>,
}

impl Checked<'_> {
    /// Remains historical even if its evidence happens to be current.
    pub fn view(&self) -> View {
        self.view
    }

    /// Exact references and original records, in first occurrence order.
    pub fn assertions(&self) -> impl ExactSizeIterator<Item = Assertion<'_>> {
        self.document
            .assertions
            .iter()
            .zip(&self.bindings)
            .map(|(a, b)| Assertion {
                record: &a.record,
                portable: b.portable,
                subject: &b.subject,
                object: &b.object,
                relation: a.relation,
                author: &a.author,
                confidence: a.confidence,
                basis: &a.basis,
                challenge: a.challenge.as_ref(),
            })
    }

    /// Encode local annotations only. No freshness or approval is serialized.
    /// The caller must separately clear any display or export.
    pub fn to_json(&self) -> Result<Vec<u8>, Error> {
        let bytes = serde_json::to_vec(&self.document).map_err(|_| Error::Malformed)?;
        if bytes.len() > validate::MAX_BYTES {
            return Err(Error::Limit);
        }
        self.context.check_revision(&self.document, self.view)?;
        Ok(bytes)
    }
}

/// First failure only. Never contains source text, paths or parser messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Limit,
    Malformed,
    UnsupportedVersion,
    InvalidReference,
    UnknownReference,
    AmbiguousIdentity,
    IncompatibleEndpoint,
    UnsupportedProjection,
    WrongRevision,
    Stale,
    UnknownFreshness,
    Unavailable,
    Redacted,
    DigestMismatch,
    DanglingAnchor,
    InvalidRange,
    InvalidDerivation,
    MissingObservation,
    InvalidProvenance,
    InvalidHistory,
    Cycle,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}
