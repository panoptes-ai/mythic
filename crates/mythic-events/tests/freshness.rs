// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Same eight-job, four-slot workload as examples/burst.rs. The source facts
//! are supplied by this trusted fixture, never inferred from job completion.
mod support;
use mythic_audit::{Checkpoint, History, Reference};
use mythic_core::architecture::freshness::{
    Branch, Comparison, Edit, FIRST_EDIT, Rule, SECOND_EDIT, Source,
};
use mythic_events::{Point, Replay, Worker};
use mythic_runtime::Command;
use std::{
    fs::{File, Permissions},
    os::unix::fs::PermissionsExt,
    time::{Duration, Instant},
};
use support::*;

fn fact(expected: Checkpoint, history: Checkpoint, point: Point) -> Option<Edit> {
    let n = point.sequence;
    if history != expected
        || !(1..=3).contains(&n)
        || point.task != task(n)
        || point.record != reference(200_000 + n)
        || point.operation
            != (Reference {
                id: id(1),
                revision: n,
            })
    {
        return None;
    }
    Some(match n {
        1 => FIRST_EDIT,
        2 => Edit {
            source: Source {
                branch: Branch::KeepTime,
                revision: 4,
            },
            rule: Rule::Saved,
        },
        _ => SECOND_EDIT,
    })
}

fn burst(serial: u32, compare: bool) -> usize {
    let temp = tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let directory = File::open(temp.path()).unwrap();
    let (mut history, genesis) = History::create(&directory, id(serial)).unwrap();
    let mut audit = genesis;
    let mut anchor = None;
    let mut worker = Worker::create(
        &directory,
        &mut history,
        genesis,
        budget(4),
        |next| {
            audit = next;
            Ok(())
        },
        |next| {
            anchor = Some(next);
            Ok(())
        },
    )
    .unwrap();
    let mut reader = compare.then(|| worker.subscribe().unwrap());
    for n in 1..=8 {
        worker
            .submit(
                &Simulation,
                ticket(n),
                stamp(n),
                request(n).as_bytes(),
                offer(n),
            )
            .unwrap();
    }
    let depth = worker.metrics(&Simulation).queued;
    assert_eq!(depth, 4);
    for n in 1..=8 {
        let (first, last) = if n % 2 == 0 {
            (Command::Cancel, Command::ConfirmCancellation)
        } else {
            (Command::Observe, Command::Evidence(reference(3)))
        };
        worker
            .send(&Simulation, task(n), id(13), stamp(100 + n), first)
            .unwrap();
        worker
            .send(&Simulation, task(n), id(13), stamp(200 + n), last)
            .unwrap();
    }
    assert_eq!(worker.metrics(&Simulation).reserved, 0);
    drop(worker);
    assert_eq!(audit.count(), 24);
    let replay = Replay::open(&directory, &mut history, anchor).unwrap();
    assert_eq!(replay.events().len(), 24);
    if let Some(reader) = reader.as_mut() {
        let held = reader.recv().unwrap();
        assert_eq!(held.skipped, 23);
        let mut live = Comparison::default();
        let mut recovered = Comparison::default();
        for event in replay.events() {
            let point = held.point(event.sequence).unwrap();
            let verified = Point::from(event);
            assert_eq!(point, verified);
            if let Some(edit) = fact(genesis, held.history, point) {
                assert!(live.append(edit).unwrap());
                assert!(fact(genesis, audit, point).is_none());
                assert!(
                    fact(
                        genesis,
                        held.history,
                        Point {
                            record: reference(0),
                            ..point
                        }
                    )
                    .is_none()
                );
            }
            if let Some(edit) = fact(genesis, genesis, verified) {
                recovered.append(edit).unwrap();
            }
        }
        for branch in [Branch::Retry, Branch::KeepTime] {
            assert_eq!(live.snapshot(branch), recovered.snapshot(branch));
            let work = live.begin(branch).unwrap();
            assert!(live.finish(work));
        }
        assert_eq!(live.snapshot(Branch::Retry).unwrap().latest, SECOND_EDIT);
        assert_eq!(
            live.snapshot(Branch::KeepTime).unwrap().latest.rule,
            Rule::Saved
        );
    }
    depth
}

#[test]
fn skipped_cursors_recover_exact_branch_facts_from_verified_replay() {
    burst(100, true);
}

#[test]
#[ignore = "20 minute paired release workload, sample process RSS separately"]
fn comparison_throughput() {
    let mut serial = 0;
    for compare in [false, true] {
        for _ in 0..4 {
            serial += 1;
            burst(serial, compare);
        }
        let start = Instant::now();
        for second in 1..=600 {
            let mut count = 0;
            let mut peak = 0;
            while start.elapsed() < Duration::from_secs(second) {
                serial += 1;
                peak = peak.max(burst(serial, compare));
                count += 1;
            }
            println!(
                "sample,{compare},{second},{},{},{peak}",
                count * 24,
                count * 8
            );
        }
    }
}
