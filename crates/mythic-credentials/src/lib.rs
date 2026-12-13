// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Host-owned, revocable access to a provider's own login.
//!
//! Keep the broker and its tickets inside the trusted host. Resolve the caller
//! from its authenticated channel, never from a field in a provider message.
//! A login observation conveys no authority to perform another effect.
#![deny(missing_docs)]

use std::{fmt, num::NonZeroU64, sync::Arc};

mod report;
pub use report::{Diagnostic, Login, Record};

/// Host identity for one authenticated adapter channel. A fresh instance
/// represents a different principal even for the same provider.
#[derive(Default)]
pub struct Adapter(Arc<()>);

/// A live binding. The public number alone cannot recreate this handle.
#[derive(Clone)]
pub struct CredentialRef(Arc<NonZeroU64>);

impl CredentialRef {
    /// Host-assigned non-secret label for records and policy lookup.
    pub fn id(&self) -> NonZeroU64 {
        *self.0
    }
}

/// Exact purpose configured for a provider-managed login.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Observe sign-in state only.
    CheckLogin,
    /// Authenticate for the bound exchange.
    Authenticate,
}

/// Host sequence for a validated v0 exchange. Issue strictly increasing
/// numbers per binding. Pin the operation, requested authority revision,
/// actor and offer to each number. Replays retain their original number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Exchange {
    /// Host handle for one immutable exchange, never a provider session ID.
    pub id: NonZeroU64,
}

/// Inputs to the trusted policy resolver and provider boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Access {
    /// Bound operation and authority.
    pub exchange: Exchange,
    /// Non-secret reference, unique in the host policy store.
    pub reference: NonZeroU64,
    /// One specific permitted use.
    pub purpose: Purpose,
}

/// Current enforcement evidence supplied by the trusted host for one access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Isolation {
    /// Required isolation is unknown, simulated or advisory.
    Unproven,
    /// Exact adoption, scope and isolation verified. Change this generation
    /// on *any* change to the binding, settings, policy or enforcement evidence.
    Enforced(NonZeroU64),
}

/// Terminal rejection of this attempt. Never retry by relaxing the policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    /// The exchange or policy inputs are invalid.
    InvalidInput,
    /// The target could not be bound safely.
    UnsafeTarget,
    /// Different adapter, purpose or excluded use.
    OutsideGrant,
    /// User settings exclude this use.
    OutsideUser,
    /// Project settings exclude this use.
    OutsideProject,
    /// Task settings exclude this use.
    OutsideTask,
    /// The offer or plan conflicts with the requested effect.
    EffectMismatch,
    /// The offer lacks a required guarantee.
    MissingGuarantee,
    /// Reference belongs to a different binding.
    WrongReference,
    /// Binding removed or host authority revoked.
    Revoked,
    /// Authority could not be resolved.
    UnresolvedAuthority,
    /// Unsupported because isolation has not been established.
    InsufficientEnforcement,
    /// Policy changed or a newer attempt superseded this result.
    Stale,
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "invalid-input",
            Self::UnsafeTarget => "unsafe-target",
            Self::OutsideGrant => "outside-grant",
            Self::OutsideUser => "outside-user",
            Self::OutsideProject => "outside-project",
            Self::OutsideTask => "outside-task",
            Self::EffectMismatch => "effect-mismatch",
            Self::MissingGuarantee => "missing-guarantee",
            Self::WrongReference => "wrong-reference",
            Self::Revoked => "revoked",
            Self::UnresolvedAuthority => "unresolved-authority",
            Self::InsufficientEnforcement => "insufficient-enforcement",
            Self::Stale => "stale",
        })
    }
}

impl std::error::Error for Rejection {}

/// Trusted host resolver for this adapter. Resolve the exact exchange afresh
/// without consulting the credential backend. Serialize updates with admission.
pub trait Policy {
    /// Evaluate all required restrictions, including secret use. Preserve
    /// the first SEC-01 rejection. Only return isolation for authorized scope.
    fn resolve(&mut self, access: Access) -> Result<Isolation, Rejection>;
}

/// Trusted bridge to a single provider-owned login. No secret retrieval API.
pub trait ProviderLogin {
    /// Only a classified outcome can cross the asynchronous boundary.
    type Response: Future<Output = Login> + Send + 'static;

    /// Admit the effect synchronously without blocking. The returned future
    /// may only wait for an already admitted observation. If use must wait,
    /// queue a preview instead and return to the broker before the effect.
    fn begin(&mut self, access: Access) -> Self::Response;
}

/// Single-use queued work. Only the broker can admit it after a fresh check.
pub struct Preview {
    reference: CredentialRef,
    access: Access,
    generation: NonZeroU64,
}

/// A backend reply awaiting revalidation. It cannot directly produce a record.
pub struct Observation {
    preview: Preview,
    login: Login,
}

struct Binding<P, B> {
    owner: Arc<()>,
    reference: CredentialRef,
    purpose: Purpose,
    policy: P,
    backend: B,
    latest: Option<Exchange>,
}

impl<P: Policy, B> Binding<P, B> {
    fn check_request(&self, caller: &Adapter, access: Access) -> Result<(), Rejection> {
        if !Arc::ptr_eq(&caller.0, &self.owner) || access.purpose != self.purpose {
            return Err(Rejection::OutsideGrant);
        }
        if self.latest.is_some_and(|last| access.exchange <= last) {
            return Err(Rejection::Stale);
        }
        Ok(())
    }

    fn generation(&mut self, access: Access) -> Result<NonZeroU64, Rejection> {
        match self.policy.resolve(access)? {
            Isolation::Unproven => Err(Rejection::InsufficientEnforcement),
            Isolation::Enforced(generation) => Ok(generation),
        }
    }

    fn recheck(&mut self, preview: &Preview) -> Result<(), Rejection> {
        if self.generation(preview.access)? != preview.generation {
            return Err(Rejection::Stale);
        }
        Ok(())
    }
}

/// One host-owned connection. Serialize policy changes, dispatch and removal
/// through this owner. Never hold a lock or borrow across the response wait.
pub struct Broker<P, B> {
    binding: Option<Binding<P, B>>,
}

impl<P: Policy, B: ProviderLogin> Broker<P, B> {
    /// Install a trusted binding with a fresh, non-secret host record ID.
    /// Never reuse IDs or derive them from external text or credential bytes.
    pub fn connect(
        owner: &Adapter,
        id: NonZeroU64,
        purpose: Purpose,
        policy: P,
        backend: B,
    ) -> (Self, CredentialRef) {
        let reference = CredentialRef(Arc::new(id));
        let binding = Binding {
            owner: Arc::clone(&owner.0),
            reference: reference.clone(),
            purpose,
            policy,
            backend,
            latest: None,
        };
        (
            Self {
                binding: Some(binding),
            },
            reference,
        )
    }

    /// Apply host policy changes between calls, including while a reply is pending.
    pub fn policy_mut(&mut self) -> Option<&mut P> {
        self.binding.as_mut().map(|binding| &mut binding.policy)
    }

    /// Check a request without accessing the provider. Keep the preview private.
    pub fn preview(
        &mut self,
        caller: &Adapter,
        reference: &CredentialRef,
        purpose: Purpose,
        exchange: Exchange,
    ) -> Result<Preview, Rejection> {
        let binding = self.binding(reference)?;
        let access = Access {
            exchange,
            reference: reference.id(),
            purpose,
        };
        binding.check_request(caller, access)?;
        let generation = binding.generation(access)?;
        Ok(Preview {
            reference: reference.clone(),
            access,
            generation,
        })
    }

    /// Recheck immediately before the effect. A newer admission supersedes
    /// older replies. Await the returned future outside the host owner.
    pub fn start(
        &mut self,
        caller: &Adapter,
        preview: Preview,
    ) -> Result<impl Future<Output = Observation> + Send + use<P, B>, Rejection> {
        let binding = self.binding(&preview.reference)?;
        let access = preview.access;
        binding.check_request(caller, access)?;
        binding.recheck(&preview)?;
        // Fence replay even if the response is lost or the wait is cancelled.
        binding.latest = Some(access.exchange);
        let response = binding.backend.begin(access);
        Ok(async move {
            Observation {
                preview,
                login: response.await,
            }
        })
    }

    /// Publish only a current observation. Login status is never cached as a grant.
    pub fn finish(&mut self, observation: Observation) -> Result<Record, Rejection> {
        let binding = self.binding(&observation.preview.reference)?;
        let access = observation.preview.access;
        if binding.latest != Some(access.exchange) {
            return Err(Rejection::Stale);
        }
        binding.recheck(&observation.preview)?;
        Ok(Record {
            reference: access.reference,
            login: observation.login,
        })
    }

    /// Revoke permanently and drop the local binding. Provider sign-in is untouched.
    /// Returns whether a binding was present.
    pub fn disconnect(&mut self) -> bool {
        self.binding.take().is_some()
    }

    fn binding(&mut self, reference: &CredentialRef) -> Result<&mut Binding<P, B>, Rejection> {
        let binding = self.binding.as_mut().ok_or(Rejection::Revoked)?;
        if !Arc::ptr_eq(&binding.reference.0, &reference.0) {
            return Err(Rejection::WrongReference);
        }
        Ok(binding)
    }
}
