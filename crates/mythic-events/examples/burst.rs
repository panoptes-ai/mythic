// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply. See TRADEMARKS.md
// at the root of this repository.
//! Fixed eight-job bursts. Sample this process's RSS externally once per second.
#[path = "../tests/support/mod.rs"]
mod support;

use mythic_audit::History;
use mythic_events::{Point, Reader, Replay, Worker};
use mythic_runtime::{Command, Phase};
use std::{
    error::Error,
    fs::{File, Permissions},
    os::unix::fs::PermissionsExt,
    thread,
    time::{Duration, Instant},
};
use support::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Detached,
    Attached,
    Held,
}

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const JOBS: u32 = 8;
const EVENTS: u32 = JOBS * 3;

fn consume(mut reader: Reader) -> (usize, Vec<Point>) {
    let mut skipped = 0;
    let mut points = Vec::new();
    while let Some(snapshot) = reader.recv() {
        assert!(snapshot.stop.is_none());
        skipped += snapshot.skipped;
        if snapshot.cursor() == EVENTS as usize {
            points = (1..=JOBS)
                .map(|n| snapshot.latest(task(n)).unwrap())
                .collect();
        }
    }
    (skipped, points)
}

fn burst(mode: Mode, serial: u32) -> Result<(usize, usize)> {
    let temp = tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir()?;
    let directory = File::open(temp.path())?;
    let (mut history, genesis) = History::create(&directory, id(serial))?;
    let mut audit = genesis;
    let mut head = None;
    let mut worker = Worker::create(
        &directory,
        &mut history,
        genesis,
        budget(4),
        |a| {
            audit = a;
            Ok(())
        },
        |a| {
            head = Some(a);
            Ok(())
        },
    )?;
    let active = if mode == Mode::Attached {
        let reader = worker.subscribe()?;
        Some(thread::spawn(move || consume(reader)))
    } else {
        None
    };
    let held = if mode == Mode::Held {
        Some(worker.subscribe()?)
    } else {
        None
    };
    for n in 1..=JOBS {
        worker.submit(
            &Simulation,
            ticket(n),
            stamp(n),
            request(n).as_bytes(),
            offer(n),
        )?;
    }
    let depth = worker.metrics(&Simulation).queued;
    assert_eq!(depth, 4);
    for n in 1..=JOBS {
        let (first, last) = if n.is_multiple_of(2) {
            (Command::Cancel, Command::ConfirmCancellation)
        } else {
            (Command::Observe, Command::Evidence(reference(3)))
        };
        worker.send(&Simulation, task(n), id(13), stamp(100 + n), first)?;
        worker.send(&Simulation, task(n), id(13), stamp(200 + n), last)?;
    }
    assert_eq!(worker.metrics(&Simulation).reserved, 0);
    drop(worker);
    let view = if let Some(active) = active {
        Some(active.join().map_err(|_| "reader failed")?)
    } else {
        held.map(consume)
    };
    assert_eq!(audit.count(), EVENTS);
    drop(history);
    let replay = Replay::open(&directory, &mut History::open(&directory)?, head)?;
    assert_eq!(replay.events().len(), EVENTS as usize);
    for n in 1..=JOBS {
        assert_eq!(
            replay.status(task(n)).unwrap().phase,
            if n.is_multiple_of(2) {
                Phase::Cancelled
            } else {
                Phase::Completed
            }
        );
    }
    if let Some((skipped, points)) = view {
        assert_eq!(points.len(), JOBS as usize);
        for point in points {
            let last = replay
                .events()
                .iter()
                .rev()
                .find(|e| e.task == point.task)
                .unwrap();
            assert_eq!(point, Point::from(last));
        }
        Ok((depth, skipped))
    } else {
        Ok((depth, 0))
    }
}

fn main() -> Result<()> {
    let mut serial = 0;
    let run = Instant::now();
    println!("mode,second,elapsed_ms,events,terminal,peak_queue,skipped,burst_us");
    for mode in [Mode::Detached, Mode::Attached, Mode::Held] {
        for _ in 0..4 {
            serial += 1;
            burst(mode, serial)?;
        }
        let start = Instant::now();
        for second in 1..=600 {
            let mut times = Vec::with_capacity(1024);
            let mut peak = 0;
            let mut skipped = 0;
            while start.elapsed() < Duration::from_secs(second) {
                serial += 1;
                let before = Instant::now();
                let (depth, coalesced) = burst(mode, serial)?;
                if times.len() == 65536 {
                    return Err("sample capacity exceeded".into());
                }
                times.push(before.elapsed().as_micros());
                peak = peak.max(depth);
                skipped += coalesced;
            }
            print!(
                "{mode:?},{second},{},{},{},{peak},{skipped},",
                run.elapsed().as_millis(),
                times.len() * EVENTS as usize,
                times.len() * JOBS as usize
            );
            for micros in times {
                print!(" {micros}");
            }
            println!();
        }
    }
    Ok(())
}
