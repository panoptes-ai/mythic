// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! SEC-01 v0 decisions for a trusted host. See the crate README for the
//! caller's FMT-02 validation, authentication and serialization obligations.
//! A decision is evidence only. No general native launch path exists.

#[cfg(feature = "marker-test")]
mod marker;
#[cfg(feature = "marker-test")]
pub use marker::{MarkerTest, VerifiedHelper};

/// FMT-01 UUID (network byte order) and revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reference {
    pub id: u128,
    pub revision: u32,
}

impl Reference {
    fn valid(self) -> bool {
        self.id >> 76 & 15 == 4
            && self.id >> 62 & 3 == 2
            && (1..=2_147_483_647).contains(&self.revision)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Observe,
    Modify,
}

/// One schema-validated, version-matched FMT-02 exchange. Free text,
/// notification preferences and imported settings have no input channel.
#[derive(Clone, Copy)]
pub struct Exchange<'a> {
    pub operation: Reference,
    pub authority: Reference,
    pub requested: Effect,
    pub offered: Effect,
    pub required: &'a [&'a str],
    pub guaranteed: &'a [&'a str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    ReadGraph,
    ReplaceGraph,
    RunAnalyzer,
    SendGraph,
    UseSigner,
    PublishReport,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scope(u8);

impl Scope {
    pub const EMPTY: Self = Self(0);
    pub const READ: Self = Self(1 << Permission::ReadGraph as u8);
    pub const MARKER: Self =
        Self((1 << Permission::ReplaceGraph as u8) | (1 << Permission::RunAnalyzer as u8));

    /// Reject duplicates instead of silently normalizing an ambiguous layer.
    pub fn from_permissions(permissions: &[Permission]) -> Option<Self> {
        let mut scope = Self::EMPTY;
        for permission in permissions {
            let bit = 1 << *permission as u8;
            if scope.0 & bit != 0 {
                return None;
            }
            scope.0 |= bit;
        }
        Some(scope)
    }

    pub fn contains(self, needs: Self) -> bool {
        self.0 & needs.0 == needs.0
    }
}

/// Resolution of this operation's requested authority by the local host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adoption {
    Revoked,
    Unresolved,
    Current {
        authority: Reference,
        effect: Effect,
        scope: Scope,
    },
}

/// The revision fences the entire host snapshot including ownership.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    pub revision: u64,
    pub adoption: Adoption,
    pub user: Option<Scope>,
    pub project: Option<Scope>,
    pub task: Option<Scope>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Simulation,
    Instruction,
    Native,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Simulated,
    Advisory,
    Unproven,
    Enforced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mechanism {
    Simulation,
    Instruction,
    Native,
    SeatbeltMarker,
    SeccompMarker,
}

impl Mechanism {
    pub fn limitations(self) -> &'static str {
        match self {
            Self::Simulation => "Supplied graph observation only. No OS effects.",
            Self::Instruction => "Advisory only. No OS effects.",
            Self::Native => "General native restrictions unverified. No dispatch.",
            Self::SeatbeltMarker => "Deprecated Seatbelt API. Disposable offline marker only.",
            Self::SeccompMarker => "Exit-only seccomp filter. Disposable offline marker only.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denial {
    InvalidInput,
    Revoked,
    UnresolvedAuthority,
    UnsafeTarget,
    OutsideGrant,
    OutsideUser,
    OutsideProject,
    OutsideTask,
    EffectMismatch,
    Stale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Allowed,
    Denied(Denial),
    /// Zero-based index of the first missing name in the validated request.
    MissingGuarantee(usize),
    InsufficientEnforcement,
    /// An admitted operation could not be confirmed. Never retry implicitly.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct Decision {
    pub operation: Reference,
    pub policy_revision: u64,
    pub resolved: Option<Reference>,
    pub mechanism: Mechanism,
    pub outcome: Outcome,
    pub scope: Scope,
}

impl Decision {
    pub const POLICY_VERSION: u8 = 0;
    pub const PLATFORM: &'static str = std::env::consts::OS;

    pub fn class(&self) -> Class {
        match self.mechanism {
            Mechanism::Simulation => Class::Simulated,
            Mechanism::Instruction => Class::Advisory,
            Mechanism::Native => Class::Unproven,
            Mechanism::SeatbeltMarker | Mechanism::SeccompMarker => match self.outcome {
                Outcome::Unknown | Outcome::InsufficientEnforcement => Class::Unproven,
                _ => Class::Enforced,
            },
        }
    }

    fn blocked(self, outcome: Outcome) -> Self {
        Self {
            outcome,
            scope: Scope::EMPTY,
            ..self
        }
    }
}

/// Check the host's complete plan against the v0 table. Only the simulation
/// can succeed here. The separate marker path derives its own exact plan.
pub fn preview(
    exchange: Exchange<'_>,
    policy: &Policy,
    needs: Scope,
    target: &str,
    mode: Mode,
) -> Decision {
    let mechanism = match mode {
        Mode::Simulation => Mechanism::Simulation,
        Mode::Instruction => Mechanism::Instruction,
        Mode::Native => Mechanism::Native,
    };
    check(exchange, policy, needs, mechanism, || {
        target == "supplied-graph"
    })
}

fn valid_names(names: &[&str]) -> bool {
    names.len() <= 16
        && names.iter().enumerate().all(|(index, name)| {
            (1..=32).contains(&name.len())
                && name.starts_with(|c: char| c.is_ascii_lowercase())
                && name
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                && !names[..index].contains(name)
        })
}

fn check(
    exchange: Exchange<'_>,
    policy: &Policy,
    needs: Scope,
    mechanism: Mechanism,
    safe_target: impl FnOnce() -> bool,
) -> Decision {
    use Denial::*;
    use Outcome::Denied;

    let mut result = Decision {
        operation: exchange.operation,
        policy_revision: policy.revision,
        resolved: None,
        mechanism,
        outcome: Denied(InvalidInput),
        scope: Scope::EMPTY,
    };
    let (Some(user), Some(project), Some(task)) = (policy.user, policy.project, policy.task) else {
        return result;
    };
    if policy.revision == 0
        || needs == Scope::EMPTY
        || !exchange.operation.valid()
        || !exchange.authority.valid()
        || !valid_names(exchange.required)
        || !valid_names(exchange.guaranteed)
    {
        return result;
    }

    let (effect, grant) = match policy.adoption {
        Adoption::Revoked => return result.blocked(Denied(Revoked)),
        Adoption::Current {
            authority,
            effect,
            scope,
        } if authority == exchange.authority => {
            result.resolved = Some(authority);
            (effect, scope)
        }
        _ => return result.blocked(Denied(UnresolvedAuthority)),
    };
    if !safe_target() {
        return result.blocked(Denied(UnsafeTarget));
    }
    if exchange.requested == Effect::Modify && effect == Effect::Observe {
        return result.blocked(Denied(OutsideGrant));
    }
    for (layer, reason) in [
        (grant, OutsideGrant),
        (user, OutsideUser),
        (project, OutsideProject),
        (task, OutsideTask),
    ] {
        if !layer.contains(needs) {
            return result.blocked(Denied(reason));
        }
    }
    if exchange.requested != exchange.offered
        || (exchange.requested == Effect::Observe && needs != Scope::READ)
    {
        return result.blocked(Denied(EffectMismatch));
    }
    if let Some(index) = exchange
        .required
        .iter()
        .position(|name| !exchange.guaranteed.contains(name))
    {
        return result.blocked(Outcome::MissingGuarantee(index));
    }
    let supported = match mechanism {
        Mechanism::Simulation => needs == Scope::READ && exchange.requested == Effect::Observe,
        Mechanism::SeatbeltMarker | Mechanism::SeccompMarker => needs == Scope::MARKER,
        Mechanism::Native | Mechanism::Instruction => false,
    };
    if !supported
        || exchange
            .required
            .iter()
            .chain(exchange.guaranteed)
            .any(|name| *name != "offline")
    {
        return result.blocked(Outcome::InsufficientEnforcement);
    }
    Decision {
        outcome: Outcome::Allowed,
        scope: needs,
        ..result
    }
}
