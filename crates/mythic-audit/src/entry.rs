// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

use crate::AuditError;
use arrayvec::{ArrayString, ArrayVec};
use serde::{Deserialize, Serialize};
use uuid::{Uuid, Variant, Version};

/// A canonical v4 UUID URN. The host assigns identities independently of content.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ArrayString<45>")]
pub struct Id(#[serde(with = "uuid::serde::urn")] pub(crate) Uuid);

impl TryFrom<ArrayString<45>> for Id {
    type Error = AuditError;

    fn try_from(value: ArrayString<45>) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}

impl TryFrom<&str> for Id {
    type Error = AuditError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let id = Uuid::try_parse(value).map_err(|_| AuditError::InvalidEntry)?;
        if id.get_version() != Some(Version::Random)
            || id.get_variant() != Variant::RFC4122
            || id.urn().encode_lower(&mut Uuid::encode_buffer()) != value
        {
            return Err(AuditError::InvalidEntry);
        }
        Ok(Self(id))
    }
}

/// Positive, bounded FMT-01 revision. Gaps are allowed.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub id: Id,
    pub revision: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Permission {
    ReadGraph,
    ReplaceGraph,
    RunAnalyzer,
    SendGraph,
    UseSigner,
    PublishReport,
}

/// Exact v0 permissions, bounded even while decoding untrusted frames.
pub type Scope = ArrayVec<Permission, 6>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Class {
    Simulated,
    Unproven,
    Advisory,
    Enforced,
}

/// First matching row of SEC-01 v0, supplied by the trusted host.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    InvalidInput,
    Revoked,
    UnresolvedAuthority,
    UnsafeTarget,
    OutsideGrant,
    OutsideUser,
    OutsideProject,
    OutsideTask,
    EffectMismatch,
    MissingGuarantee,
    InsufficientEnforcement,
    Satisfied,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionResult {
    Denied,
    Unsupported,
    Allowed,
}

/// A historical decision. Never use it to release a new effect.
#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub resolved_revision: Option<u32>,
    pub scope: Scope,
    pub class: Class,
    pub reason: Reason,
}

impl Decision {
    pub fn result(&self) -> DecisionResult {
        match self.reason {
            Reason::Satisfied => DecisionResult::Allowed,
            Reason::MissingGuarantee | Reason::InsufficientEnforcement => {
                DecisionResult::Unsupported
            }
            _ => DecisionResult::Denied,
        }
    }

    fn consistent(&self, requested: Reference) -> bool {
        let resolved = !matches!(
            self.reason,
            Reason::InvalidInput | Reason::Revoked | Reason::UnresolvedAuthority
        );
        if self.resolved_revision != resolved.then_some(requested.revision) {
            return false;
        }
        if self.result() != DecisionResult::Allowed {
            return self.scope.is_empty();
        }
        match self.class {
            Class::Simulated => self.scope.as_slice() == [Permission::ReadGraph],
            Class::Advisory | Class::Unproven => false,
            Class::Enforced => {
                !self.scope.is_empty()
                    && self
                        .scope
                        .iter()
                        .enumerate()
                        .all(|(i, p)| !self.scope[..i].contains(p))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Success,
    Failure,
    Cancelled,
    Unknown,
}

/// One source per event. There is deliberately no combined success flag.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Observation {
    DecisionOnly,
    ProviderClaim(Outcome),
    LocalProcess(Outcome),
    IndependentCheck(Outcome),
}

/// Host-projected metadata for one event in a v0 execution exchange.
/// `record` identifies this redacted observation, distinct from the
/// request's `required_evidence`. The host binds all references to the exchange.
#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub record: Reference,
    pub observed_at: ObservedAt,
    pub actor: Id,
    pub intent: Reference,
    pub contract: Reference,
    pub execution_version: u8,
    pub policy_version: u8,
    pub operation: Reference,
    pub requested_authority: Reference,
    pub required_evidence: Reference,
    pub decision: Decision,
    pub observation: Observation,
}

impl Entry {
    pub(crate) fn validate(&self) -> Result<(), AuditError> {
        let refs = [
            self.intent,
            self.contract,
            self.operation,
            self.requested_authority,
            self.required_evidence,
        ];
        if self.execution_version != 0
            || self.policy_version != 0
            || !(1..=i32::MAX as u32).contains(&self.record.revision)
            || refs
                .iter()
                .any(|r| r.id == self.record.id || !(1..=i32::MAX as u32).contains(&r.revision))
            || !self.decision.consistent(self.requested_authority)
        {
            return Err(AuditError::InvalidEntry);
        }
        Ok(())
    }
}

/// FMT-01 specifies UTC shape only. Time never determines record order.
#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ArrayString<20>")]
pub struct ObservedAt(ArrayString<20>);

impl ObservedAt {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for ObservedAt {
    type Error = AuditError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from(ArrayString::from(value).map_err(|_| AuditError::InvalidEntry)?)
    }
}

impl TryFrom<ArrayString<20>> for ObservedAt {
    type Error = AuditError;

    fn try_from(value: ArrayString<20>) -> Result<Self, Self::Error> {
        let pattern = b"dddd-dd-ddTdd:dd:ddZ";
        if value.len() != pattern.len()
            || !value.bytes().zip(pattern).all(|(byte, &expected)| {
                if expected == b'd' {
                    byte.is_ascii_digit()
                } else {
                    byte == expected
                }
            })
        {
            return Err(AuditError::InvalidEntry);
        }
        Ok(Self(value))
    }
}
