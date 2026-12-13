// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Host-owned context selection for a single simulated v0 exchange.
//!
//! Only the trusted host supplies bindings, classifications, provenance and
//! policy. Text is opaque data. No selection authorizes a real provider effect.
//! See [`Selector`] for inspection, queueing and synchronous revalidation.
#![deny(missing_docs)]

use std::{num::NonZeroU64, sync::Arc};

pub use mythic_credentials::{Diagnostic, Exchange, Rejection};

const MAX_SOURCES: usize = 64;
const MAX_BYTES: usize = 64 * 1024;
const MAX_PARENTS: usize = 8;
const MAX_DEPTH: usize = 8;

/// Non-secret host identity for immutable bytes, classification and lineage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceRef {
    /// Stable numeric label. Never derive this from sensitive text.
    pub id: NonZeroU64,
    /// Change on any change to the source or its provenance.
    pub revision: NonZeroU64,
}

/// Assigned at ingress by the host, never inferred from the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Direct operator input. Even instructions cannot change permissions.
    UserInstruction,
    /// Checkout data including comments and documentation.
    Repository,
    /// Independently supplied evidence.
    Evidence,
    /// Observed trace with identified inputs.
    Trace,
    /// Tool response with identified inputs.
    Tool,
    /// Model response with identified inputs.
    Model,
    /// Derived summary with identified inputs.
    Summary,
    /// Incomplete or unverifiable provenance.
    Unknown,
}

/// A positive host classification is necessary even for allowlisted sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitivity {
    /// Eligible for consideration by context policy.
    Shareable,
    /// Includes secrets and local-only data.
    Restricted,
    /// No reliable classification.
    Unknown,
}

/// One borrowed input. Keep raw sources out of logs, history and queues.
pub struct Source<'a> {
    /// Exact host revision.
    pub key: SourceRef,
    /// Trust channel.
    pub origin: Origin,
    /// Host classification independent of the source's own claims.
    pub sensitivity: Sensitivity,
    /// Complete direct inputs, listed earlier in the same snapshot.
    pub parents: &'a [SourceRef],
    /// Untrusted UTF-8 content. Never interpreted as settings.
    pub text: &'a str,
}

/// Synthetic destinations only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    /// Synthetic Codex profile.
    Codex,
    /// Synthetic Claude profile.
    Claude,
}

/// Harness declaration. A declaration alone cannot satisfy the boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collection {
    /// Claims to consume just the supplied excerpts.
    SuppliedOnly,
    /// Can collect other inputs outside the selector.
    Independent,
    /// Incomplete visibility or advisory controls.
    Unknown,
}

/// Exact harness configuration considered by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Harness {
    /// Selected provider.
    pub provider: Provider,
    /// Host label for one build, mode, account and destination.
    pub mode: NonZeroU64,
    /// Declared context collection behavior.
    pub collection: Collection,
}

/// Host-resolved caller and destination for one immutable v0 exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    /// Authenticated owner generation, rotated on change of ownership.
    pub owner: NonZeroU64,
    /// Host handle binding request, offer, operation and grant revisions.
    pub exchange: Exchange,
    /// Selected adapter profile.
    pub harness: Harness,
}

/// Host projection of required guarantees after authority resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Traffic {
    /// No provider-bound step, even in the rehearsal.
    Offline,
    /// May exercise the in-memory sink only.
    Simulation,
}

/// Independent host observation of collection controls in the simulation.
/// A harness declaration cannot supply this record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollectionEvidence {
    /// Public host label for the observation.
    pub reference: NonZeroU64,
    /// Exact caller, exchange and harness covered.
    pub binding: Binding,
    /// Policy for which exclusions were checked.
    pub policy_revision: NonZeroU64,
}

/// Complete trusted inputs at one instant. Serialize changes with admission.
pub struct Context<'a> {
    /// Exact policy target.
    pub binding: Binding,
    /// Immutable revision of the host policy decision.
    pub policy_revision: NonZeroU64,
    /// Preserve the host's first rejection. Login conveys no authority.
    pub authority: Result<Traffic, Rejection>,
    /// Leave absent for unsupported, advisory and real harness modes.
    pub evidence: Option<CollectionEvidence>,
    /// Exact source revisions permitted for this binding, including ancestors.
    pub allowed: &'a [SourceRef],
    /// Current inputs in dependency order. One revision per source identity.
    pub sources: &'a [Source<'a>],
}

/// Safe reasons for refusing a source or a whole operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denial {
    /// The upstream host refused the operation.
    Authority(Rejection),
    /// The exchange forbids provider traffic.
    Offline,
    /// The host cannot establish exclusive control of the supplied context.
    UnsupportedCollection,
    /// Snapshot or selection exceeds a resource limit.
    Limit,
    /// Ambiguous identity, duplicate selection or empty request.
    InvalidInput,
    /// Missing, stale, cyclic or incompatible lineage.
    Provenance(SourceRef),
    /// This revision or an ancestor is outside the allowlist.
    Excluded(SourceRef),
    /// Restricted or unclassified source or ancestor.
    Sensitive(SourceRef),
    /// Different caller, exchange, destination or changed snapshot.
    Stale,
    /// This exchange has already crossed the simulated boundary.
    AlreadyDisclosed,
}

/// Local eligibility, independent of whether the harness may run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    /// Source under consideration.
    pub key: SourceRef,
    /// Original trust channel.
    pub origin: Origin,
    /// Eligible derivation depth (zero for original inputs) or the first refusal.
    pub eligibility: Result<usize, Denial>,
}

/// Payload-free preview suitable for local decision history.
#[derive(Debug, PartialEq, Eq)]
pub struct Inspection {
    /// Evaluated destination and caller.
    pub binding: Binding,
    /// Evaluated policy revision.
    pub policy_revision: NonZeroU64,
    /// Collection evidence reference or exchange-wide denial. Check sources separately.
    pub admission: Result<NonZeroU64, Denial>,
    /// Decisions in host input order.
    pub sources: Vec<Decision>,
}

/// One selected excerpt. Only the local preview and inert sink see text.
pub struct Excerpt<'a> {
    /// Preserve identity and trust channel separately from the bytes.
    pub key: SourceRef,
    /// Trust channel for the receiver.
    pub origin: Origin,
    /// Opaque, untrusted data.
    pub text: &'a str,
}

/// Single-use queue entry. Carries no text or transferable permission.
pub struct Selection {
    generation: Arc<()>,
    keys: Vec<SourceRef>,
}

/// Observation after the simulated boundary was crossed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No acknowledgement. A missing reply does not permit replay.
    Unknown,
    /// The in-memory receiver acknowledged the excerpts.
    Recorded,
    /// The receiver reported a classified error after release.
    Error(Diagnostic),
}

/// Immutable evidence of an earlier simulated release, including failures.
#[derive(Debug, PartialEq, Eq)]
pub struct Disclosure {
    /// Original owner, exchange and destination.
    pub binding: Binding,
    /// Policy at release time.
    pub policy_revision: NonZeroU64,
    /// Host observation that supported this admission.
    pub evidence: NonZeroU64,
    /// Exact revisions delivered, in selection order.
    pub sources: Vec<SourceRef>,
    /// Acknowledgement status, independent of later policy.
    pub outcome: Outcome,
}

impl Context<'_> {
    fn admission(&self) -> Result<NonZeroU64, Denial> {
        if self.authority.map_err(Denial::Authority)? == Traffic::Offline {
            return Err(Denial::Offline);
        }
        let evidence = self.evidence.ok_or(Denial::UnsupportedCollection)?;
        if self.binding.harness.collection != Collection::SuppliedOnly
            || evidence.binding != self.binding
            || evidence.policy_revision != self.policy_revision
        {
            return Err(Denial::UnsupportedCollection);
        }
        Ok(evidence.reference)
    }

    fn decisions(&self) -> Result<Vec<Decision>, Denial> {
        if self.sources.len() > MAX_SOURCES || self.allowed.len() > MAX_SOURCES {
            return Err(Denial::Limit);
        }
        let mut remaining = MAX_BYTES;
        let mut rows = Vec::with_capacity(self.sources.len());
        for (index, key) in self.allowed.iter().enumerate() {
            if self.allowed[..index].iter().any(|prior| prior.id == key.id) {
                return Err(Denial::InvalidInput);
            }
        }
        for source in self.sources {
            remaining = remaining
                .checked_sub(source.text.len())
                .ok_or(Denial::Limit)?;
            if source.parents.len() > MAX_PARENTS {
                return Err(Denial::Limit);
            }
            if rows
                .iter()
                .any(|row: &Decision| row.key.id == source.key.id)
            {
                return Err(Denial::InvalidInput);
            }
            let eligibility = self.evaluate(source, &rows);
            rows.push(Decision {
                key: source.key,
                origin: source.origin,
                eligibility,
            });
        }
        Ok(rows)
    }

    // A parent must already have been evaluated. This bounds work even for a
    // densely shared graph and makes cycles fail closed without recursion.
    fn evaluate(&self, source: &Source<'_>, rows: &[Decision]) -> Result<usize, Denial> {
        let key = source.key;
        let valid = match source.origin {
            Origin::UserInstruction | Origin::Repository | Origin::Evidence => {
                source.parents.is_empty()
            }
            Origin::Trace | Origin::Tool | Origin::Model | Origin::Summary => {
                !source.parents.is_empty()
            }
            Origin::Unknown => false,
        };
        if !valid {
            return Err(Denial::Provenance(key));
        }
        if source.sensitivity != Sensitivity::Shareable {
            return Err(Denial::Sensitive(key));
        }
        if !self.allowed.contains(&key) {
            return Err(Denial::Excluded(key));
        }
        let mut depth = 0;
        for parent in source.parents {
            let row = rows
                .iter()
                .find(|row| row.key == *parent)
                .ok_or(Denial::Provenance(*parent))?;
            depth = depth.max(row.eligibility? + 1);
            if depth > MAX_DEPTH {
                return Err(Denial::Limit);
            }
        }
        Ok(depth)
    }
}

/// One trusted owner per exchange. Keep the owner across policy changes.
/// No provider, file or network access is implemented here.
pub struct Selector<'a> {
    current: Context<'a>,
    generation: Arc<()>,
    disclosure: Option<Disclosure>,
}

impl<'a> Selector<'a> {
    /// Install an initial snapshot from the trusted host.
    pub fn new(current: Context<'a>) -> Self {
        Self {
            current,
            generation: Arc::new(()),
            disclosure: None,
        }
    }

    /// Install a complete replacement, fencing queued work even after a
    /// revoke-and-restore sequence or a malformed replacement.
    pub fn replace(&mut self, current: Context<'a>) {
        self.generation = Arc::new(());
        self.current = current;
    }

    /// Assess every source without exposing text. Reject ambiguous or oversized snapshots.
    pub fn inspect(&self) -> Result<Inspection, Denial> {
        Ok(Inspection {
            binding: self.current.binding,
            policy_revision: self.current.policy_revision,
            admission: self.current.admission().and_then(|reference| {
                if self.disclosure.is_some() {
                    Err(Denial::AlreadyDisclosed)
                } else {
                    Ok(reference)
                }
            }),
            sources: self.current.decisions()?,
        })
    }

    /// Local inspection can work offline. Never show excluded or denied content.
    pub fn excerpt(&self, key: SourceRef) -> Result<Excerpt<'_>, Denial> {
        self.current.authority.map_err(Denial::Authority)?;
        self.lookup(key, &self.current.decisions()?)
    }

    fn lookup(&self, key: SourceRef, decisions: &[Decision]) -> Result<Excerpt<'a>, Denial> {
        let (source, row) = self
            .current
            .sources
            .iter()
            .zip(decisions)
            .find(|(_, row)| row.key == key)
            .ok_or(Denial::Provenance(key))?;
        row.eligibility?;
        Ok(Excerpt {
            key,
            origin: row.origin,
            text: source.text,
        })
    }

    /// Queue exactly the requested subset. A single denial blocks the entire batch.
    pub fn select(&self, keys: &[SourceRef]) -> Result<Selection, Denial> {
        if keys.len() > MAX_SOURCES {
            return Err(Denial::Limit);
        }
        if keys.is_empty() {
            return Err(Denial::InvalidInput);
        }
        let inspection = self.inspect()?;
        inspection.admission?;
        let mut selected = Vec::with_capacity(keys.len());
        for &key in keys {
            self.lookup(key, &inspection.sources)?;
            if selected.contains(&key) {
                return Err(Denial::InvalidInput);
            }
            selected.push(key);
        }
        Ok(Selection {
            generation: Arc::clone(&self.generation),
            keys: selected,
        })
    }

    /// Present the authenticated binding again after any wait. Recheck all
    /// inputs immediately before calling a trusted, synchronous in-memory
    /// recorder. Never attach a transport. A denial makes zero calls.
    pub fn simulate(
        &mut self,
        caller: Binding,
        selection: Selection,
        record: impl FnOnce(&[Excerpt<'_>]) -> Result<(), Diagnostic>,
    ) -> Result<&Disclosure, Denial> {
        if caller != self.current.binding || !Arc::ptr_eq(&self.generation, &selection.generation) {
            return Err(Denial::Stale);
        }
        let inspection = self.inspect()?;
        let evidence = inspection.admission?;
        let excerpts = selection
            .keys
            .iter()
            .map(|&key| self.lookup(key, &inspection.sources))
            .collect::<Result<Vec<_>, _>>()?;
        // Fence replay before yielding even to the trusted test receiver.
        let disclosure = self.disclosure.insert(Disclosure {
            binding: caller,
            policy_revision: inspection.policy_revision,
            evidence,
            sources: selection.keys,
            outcome: Outcome::Unknown,
        });
        disclosure.outcome = match record(&excerpts) {
            Ok(()) => Outcome::Recorded,
            Err(error) => Outcome::Error(error),
        };
        Ok(disclosure)
    }

    /// Historical metadata survives replacement and revocation. No recall is implied.
    pub fn disclosure(&self) -> Option<&Disclosure> {
        self.disclosure.as_ref()
    }
}
