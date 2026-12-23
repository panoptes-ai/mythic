// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Resolve a whole batch before checking any cross-assertion history.
use crate::{
    Annotation, Author, Basis, Challenge, Checked, Context, Document, Endpoint, Error, Reference,
    Relation, Role, View, evidence::Evidence,
};
use mythic_store::content_id;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const MAX_BYTES: usize = 1 << 20;

fn decode<T: DeserializeOwned + Serialize>(json: &[u8]) -> Result<T, Error> {
    if json.len() > MAX_BYTES {
        return Err(Error::Limit);
    }
    let data = serde_json::from_slice(json).map_err(|_| Error::Malformed)?;
    // Serde also accepts positional arrays for structs. Only object
    // references and the declared tagged variants belong to this format.
    let input: Value = serde_json::from_slice(json).map_err(|_| Error::Malformed)?;
    if input != serde_json::to_value(&data).map_err(|_| Error::Malformed)? {
        return Err(Error::Malformed);
    }
    Ok(data)
}

/// Compute the first v0 source digest for a single v1 assertion object.
/// This checks encoding only. Use [Context::validate] to verify the batch.
pub fn annotation_content_id(json: &[u8], subject: Role, object: Role) -> Result<String, Error> {
    decode::<Annotation>(json)?.source_digest(subject, object)
}

fn uuid(id: &str) -> bool {
    id.len() == 45
        && id.strip_prefix("urn:uuid:").is_some_and(|uuid| {
            uuid.bytes().enumerate().all(|(i, b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                14 => b == b'4',
                19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
                _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
            })
        })
}

impl Reference {
    pub(super) fn check(&self) -> Result<(), Error> {
        if uuid(&self.id) && (1..=2_147_483_647).contains(&self.revision) {
            Ok(())
        } else {
            Err(Error::InvalidReference)
        }
    }

    fn read(value: &Value) -> Result<Self, Error> {
        let key = Self::deserialize(value).map_err(|_| Error::InvalidReference)?;
        key.check()?;
        Ok(key)
    }
}

// Snapshot has already rejected v0 schema, identity-kind and payload conflicts.
pub(super) struct Records<'a>(BTreeMap<(&'a str, u64), &'a Value>);

impl<'a> Records<'a> {
    fn index(records: &'a [Value]) -> Result<Self, Error> {
        let mut index = BTreeMap::new();
        for record in records {
            let id = record["id"].as_str().ok_or(Error::InvalidReference)?;
            let revision = record["revision"].as_u64().ok_or(Error::InvalidReference)?;
            index.insert((id, revision), record);
        }
        Ok(Self(index))
    }

    pub(super) fn resolve(&self, key: &Reference, kind: &str) -> Result<&'a Value, Error> {
        key.check()?;
        let value = self
            .0
            .get(&(key.id.as_str(), u64::from(key.revision)))
            .ok_or(Error::UnknownReference)?;
        if value["kind"] != kind {
            return Err(Error::IncompatibleEndpoint);
        }
        Ok(value)
    }

    pub(super) fn has_newer(&self, key: &Reference) -> bool {
        let id = key.id.as_str();
        self.0
            .range((id, u64::from(key.revision) + 1)..=(id, u64::MAX))
            .next()
            .is_some()
    }
}

impl Role {
    fn kind(self) -> &'static str {
        if self == Self::Decision {
            "decision"
        } else {
            "responsibility"
        }
    }
}

impl Relation {
    // Narrower domain semantics require an independently stated compatible
    // v0 assertion. Never generate a predicate from a domain label.
    fn predicate(self, from: Role, to: Role) -> Result<&'static str, Error> {
        use Role::{Application, Component, Concern, Decision, Interface, System};
        match (self, from, to) {
            (Self::Owns, Component | Application | System, Concern)
            | (Self::Exposes, Component | Application | System, Interface) => Ok("implements"),
            (
                Self::Flow | Self::ObservedFlow,
                Component | Application | System,
                Component | Application | System,
            )
            | (Self::Decides, Component | Application | System, Decision) => Ok("affects"),
            (Self::PartOf, Component, Application) | (Self::PartOf, Application, System) => {
                Ok("supports")
            }
            _ => Err(Error::IncompatibleEndpoint),
        }
    }
}

pub(super) struct Binding<'a> {
    pub(super) portable: &'a Value,
    pub(super) subject: Endpoint,
    pub(super) object: Endpoint,
    replacement: Option<Reference>,
}

impl Annotation {
    // An annotation is source material for the portable statement. Bind
    // both endpoint roles too, without requiring changes to their records.
    fn source_digest(&self, subject: Role, object: Role) -> Result<String, Error> {
        let source =
            serde_json::to_vec(&(1, subject, object, self)).map_err(|_| Error::Malformed)?;
        Ok(content_id(&source))
    }

    fn bind<'a>(
        &self,
        records: &Records<'a>,
        roles: &BTreeMap<&Reference, Role>,
    ) -> Result<Binding<'a>, Error> {
        let portable = records.resolve(&self.record, "relationship")?;
        let endpoint = |field: &str| {
            let key = Reference::read(&portable[field])?;
            let role = *roles.get(&key).ok_or(Error::UnknownReference)?;
            Ok::<_, Error>(Endpoint { record: key, role })
        };
        let subject = endpoint("subject")?;
        let object = endpoint("object")?;
        if subject.record.id == object.record.id {
            return Err(Error::IncompatibleEndpoint);
        }
        if portable["predicate"] != self.relation.predicate(subject.role, object.role)? {
            return Err(Error::UnsupportedProjection);
        }
        let replacement = portable
            .get("superseded_by")
            .map(Reference::read)
            .transpose()?;
        if replacement.is_some() != (portable["lifecycle"] == "superseded") {
            return Err(Error::InvalidHistory);
        }
        if let Author::Human(actor) | Author::Agent(actor) = &self.author
            && !uuid(actor)
        {
            return Err(Error::InvalidProvenance);
        }
        let inferred = matches!(self.basis, Basis::Inference { .. });
        if inferred != (portable["classification"] == "inferred")
            || (matches!(self.challenge, Some(Challenge::Corrects(_)))
                && !(matches!(self.author, Author::Human(_))
                    && matches!(self.basis, Basis::Statement(_))))
        {
            return Err(Error::InvalidProvenance);
        }
        Ok(Binding {
            portable,
            subject,
            object,
            replacement,
        })
    }

    fn challenge_target(&self) -> Option<&Reference> {
        match &self.challenge {
            Some(Challenge::CompetesWith(key) | Challenge::Corrects(key)) => Some(key),
            None => None,
        }
    }
}

fn history(assertions: &[Annotation], bindings: &[Binding<'_>]) -> Result<(), Error> {
    let by_key: BTreeMap<_, _> = assertions
        .iter()
        .zip(bindings)
        .map(|(a, b)| (&a.record, (a, b)))
        .collect();
    let mut pending = BTreeMap::new();
    for (key, (a, binding)) in &by_key {
        let mut links = Vec::new();
        for target in [a.challenge_target(), binding.replacement.as_ref()]
            .into_iter()
            .flatten()
        {
            target.check()?;
            let (other, prior) = by_key.get(target).ok_or(Error::UnknownReference)?;
            let same_topic = match a.relation {
                Relation::PartOf | Relation::Flow | Relation::ObservedFlow => {
                    binding.subject == prior.subject
                }
                _ => binding.object == prior.object,
            };
            if a.relation != other.relation || !same_topic {
                return Err(Error::InvalidHistory);
            }
            links.push(target);
        }
        pending.insert(*key, links);
    }
    // Peel leaves in bounded passes. No recursion on imported graph depth.
    let mut done = BTreeSet::new();
    while !pending.is_empty() {
        let before = pending.len();
        pending.retain(|key, links| {
            if links.iter().all(|link| done.contains(link)) {
                done.insert(*key);
                false
            } else {
                true
            }
        });
        if pending.len() == before {
            return Err(Error::Cycle);
        }
    }
    Ok(())
}

fn deduplicate<T: PartialEq>(
    items: &mut Vec<T>,
    key: impl Fn(&T) -> &Reference,
) -> Result<(), Error> {
    let mut seen = BTreeMap::new();
    let mut keep = Vec::with_capacity(items.len());
    for item in items.iter() {
        match seen.insert(key(item), item) {
            Some(previous) if previous != item => return Err(Error::AmbiguousIdentity),
            Some(_) => keep.push(false),
            None => keep.push(true),
        }
    }
    let mut keep = keep.into_iter();
    items.retain(|_| keep.next() == Some(true));
    Ok(())
}

impl<'a> Context<'a> {
    /// Decode and validate the entire document or return its first failure.
    /// Replays collapse only when the complete annotation agrees.
    pub fn validate(&'a self, json: &[u8], view: View) -> Result<Checked<'a>, Error> {
        let mut document: Document = decode(json)?;
        if document.version != 1 {
            return Err(Error::UnsupportedVersion);
        }
        if document.endpoints.len() > 256 || document.assertions.len() > 256 {
            return Err(Error::Limit);
        }
        if !uuid(&document.scope) {
            return Err(Error::InvalidReference);
        }
        self.check_revision(&document, view)?;
        deduplicate(&mut document.endpoints, |e| &e.record)?;
        deduplicate(&mut document.assertions, |a| &a.record)?;
        let records = Records::index(self.records.records())?;
        let mut roles = BTreeMap::new();
        for e in &document.endpoints {
            records.resolve(&e.record, e.role.kind())?;
            roles.insert(&e.record, e.role);
        }
        let evidence = Evidence::new(self, view)?;
        let mut bindings = Vec::with_capacity(document.assertions.len());
        for annotation in &document.assertions {
            bindings.push(annotation.bind(&records, &roles)?);
            evidence.check(&records, annotation)?;
        }
        history(&document.assertions, &bindings)?;
        for (a, binding) in document.assertions.iter().zip(&bindings) {
            let digest = a.source_digest(binding.subject.role, binding.object.role)?;
            if binding
                .portable
                .pointer("/sources/0/content_id")
                .and_then(Value::as_str)
                != Some(&digest)
            {
                return Err(Error::AmbiguousIdentity);
            }
        }
        self.check_revision(&document, view)?;
        Ok(Checked {
            context: self,
            document,
            view,
            bindings,
        })
    }
}
