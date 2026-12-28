// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Opt-in measurement only. Normal windows have no timer or idle work.
//! The producer emits counts alone and never has access to text or the view.
use super::*;
use mythic_core::replay::{BATCH, Journal, RECORDS};
use std::{cell::RefCell, time::Instant};

#[derive(Default)]
struct Samples {
    input: Vec<u128>,
    frame: Vec<u128>,
}

fn report(name: &str, mut values: Vec<u128>) {
    values.sort_unstable();
    if !values.is_empty() {
        let percentile = |p: usize| values[(values.len() * p).div_ceil(100) - 1];
        eprintln!(
            "{name}_us {} {} {}",
            values.len(),
            percentile(95usize),
            percentile(99usize)
        );
    }
}

pub(super) struct Workload {
    _producer: Task<()>,
    _viewer: Option<Task<()>>,
    pub count: u32,
    pending: Option<Instant>,
    samples: Rc<RefCell<Samples>>,
}

impl Workload {
    // GPUI 0.3 runs next-frame callbacks *before* drawing. A deferred effect
    // from Render runs after the draw/present window update instead. This is
    // software submission timing, not monitor scanout or device latency.
    pub fn on_render(&mut self, cx: &mut App) {
        let Some(input) = self.pending.take() else {
            return;
        };
        let render = Instant::now();
        let samples = Rc::clone(&self.samples);
        cx.defer(move |_| {
            let presented = Instant::now();
            let mut times = samples.borrow_mut();
            times
                .input
                .push(presented.duration_since(input).as_micros());
            times
                .frame
                .push(presented.duration_since(render).as_micros());
        });
    }

    pub fn start(window: &Window, cx: &Context<FoundationView>) -> Option<Self> {
        let mode = std::env::args_os().nth(1)?;
        let navigate = mode == "--measure-navigation";
        let (mut journal, viewer) = if mode == "--measure-quiet" {
            (Journal::default(), None)
        } else if mode == "--measure-held" || navigate {
            let (journal, viewer) = Journal::with_viewer();
            (journal, Some(viewer))
        } else {
            return None;
        };
        let executor = cx.background_executor().clone();
        let producer = cx.background_spawn(async move {
            executor.timer(Duration::from_secs(5)).await;
            let start = Instant::now();
            for i in 0..RECORDS / BATCH {
                let due = Duration::from_millis(u64::from(i + 1) * 100);
                executor.timer(due.saturating_sub(start.elapsed())).await;
                let batch = std::array::from_fn(|n| i * BATCH + 1 + n as u32);
                if let Err(err) = journal.append(&batch) {
                    eprintln!("replay halted {err:?}");
                    return;
                }
                if (i + 1) % 10 == 0 {
                    eprintln!(
                        "sample {} {} {:?}",
                        start.elapsed().as_millis(),
                        journal.records().len(),
                        journal.pending()
                    );
                }
            }
            let elapsed = start.elapsed();
            let complete = journal.records().iter().copied().eq(1..=RECORDS);
            eprintln!(
                "complete {complete} {} {}",
                journal.records().len(),
                elapsed.as_micros()
            );
        });
        let capacity = (RECORDS / BATCH) as usize;
        let samples = Rc::new(RefCell::new(Samples {
            input: Vec::with_capacity(capacity),
            frame: Vec::with_capacity(capacity),
        }));
        let consumer = viewer.map(|mut viewer| {
            let times = Rc::clone(&samples);
            cx.spawn_in(window, async move |view, cx| {
                while let Some(snapshot) = viewer.next_snapshot().await {
                    if view
                        .update_in(cx, |state, w, cx| {
                            if let Some(workload) = &mut state.workload {
                                workload.count = snapshot.processed;
                                workload.pending.get_or_insert_with(Instant::now);
                            }
                            if navigate && state.panel.is_none() {
                                let moment = Moment::ALL[(snapshot.updates % 3) as usize];
                                state.act(Action::Moment(moment), w, cx);
                            } else {
                                cx.notify();
                            }
                        })
                        .is_err()
                    {
                        return;
                    }
                }
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                let result = times.take();
                cx.background_spawn(async move {
                    report(if navigate { "navigation" } else { "update" }, result.input);
                    report("frame", result.frame);
                })
                .await;
            })
        });
        Some(Self {
            _producer: producer,
            _viewer: consumer,
            count: 0,
            pending: None,
            samples,
        })
    }
}
