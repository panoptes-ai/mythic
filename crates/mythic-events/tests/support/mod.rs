// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.

//! Fixed synthetic host and v0 exchanges for the tests and burst workload.
use mythic_audit::{Id, ObservedAt, Reference};
use mythic_enforcement::{self as sec, Adoption, Effect, Policy, Scope};
use mythic_runtime::{Binding, Stamp, TaskId};
use mythic_scheduler::{Authority, Budget, Host, Ticket};
use serde_json::json;
use std::time::Duration;

pub fn id(n: u32) -> Id {
    Id::try_from(format!("urn:uuid:00000000-0000-4000-8000-{n:012x}").as_str()).unwrap()
}
pub fn reference(n: u32) -> Reference {
    Reference {
        id: id(n),
        revision: 1,
    }
}
pub fn task(n: u32) -> TaskId {
    TaskId(id(100_000 + n))
}
pub fn ticket(n: u32) -> Ticket {
    Ticket {
        binding: Binding {
            task: task(n),
            actor: id(10),
            intent: reference(11),
            contract: reference(12),
        },
        owner: id(13),
        policy_revision: 7,
    }
}
pub fn stamp(n: u32) -> Stamp {
    Stamp {
        command_id: id(200_000 + n),
        observed_at: ObservedAt::try_from("2026-12-27T00:00:00Z").unwrap(),
    }
}
pub fn budget(concurrency: usize) -> Budget {
    Budget {
        source: id(14),
        revision: 1,
        concurrency,
        queue_capacity: 8,
        mandatory: None,
    }
}
pub struct Simulation;
impl Host for Simulation {
    fn current(&self, _: &Binding, _: Reference) -> Option<Authority> {
        Some(Authority {
            owner: id(13),
            policy: Policy {
                revision: 7,
                adoption: Adoption::Current {
                    authority: sec::Reference {
                        id: 0x4000_8000_0000_0000_0002,
                        revision: 1,
                    },
                    effect: Effect::Observe,
                    scope: Scope::READ,
                },
                user: Some(Scope::READ),
                project: Some(Scope::READ),
                task: Some(Scope::READ),
            },
        })
    }
    fn now(&self) -> Duration {
        Duration::ZERO
    }
}

pub fn request(n: u32) -> String {
    json!({"version":0,"operation":Reference{id:id(1),revision:n},"authority":reference(2),
        "objective":"Explain ordering","instruction":"Inspect only the synthetic graph",
        "constraints":["Read only"],"expected_result":"Ordered list","evidence":reference(3),
        "required":if n.is_multiple_of(2) {vec![]}else{vec!["offline"]},"effect":"observe"})
    .to_string()
}

// Alternate simulated provider profiles on the same host contract.
pub fn offer(n: u32) -> &'static [u8] {
    if n.is_multiple_of(2) {
        br#"{"version":0,"guaranteed":[],"effect":"observe"}"#
    } else {
        br#"{"version":0,"guaranteed":["offline"],"effect":"observe"}"#
    }
}
