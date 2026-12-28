// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Finite, ordered fixture input. A slow viewer can skip snapshots, never records.
//! The single producer owns the journal. Only its cheap projection crosses threads.
use std::{
    future::poll_fn,
    sync::{Arc, Mutex},
    task::{Poll, Waker},
};

pub const RECORDS: u32 = 600_000;
pub const BATCH: u32 = 100;
pub type Batch = [u32; BATCH as usize];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub processed: u32,
    pub updates: u32,
}

#[derive(Default)]
struct Slot {
    pending: Option<Snapshot>,
    waiter: Option<Waker>,
    consumed: u32,
    closed: bool,
}

pub struct Journal {
    ids: Box<[u32]>,
    count: u32,
    slot: Option<Arc<Mutex<Slot>>>,
}

pub struct Viewer(Arc<Mutex<Slot>>);

#[derive(Debug, PartialEq, Eq)]
pub enum Rejected {
    OutOfOrder,
    Full,
    Closed,
}

impl Default for Journal {
    fn default() -> Self {
        // Touch the whole bounded recording once during warmup. Neither new
        // allocations nor an ever-growing resident set follow the event rate.
        Self::new(None)
    }
}

impl Journal {
    fn new(slot: Option<Arc<Mutex<Slot>>>) -> Self {
        Self {
            ids: vec![u32::MAX; RECORDS as usize].into_boxed_slice(),
            count: 0,
            slot,
        }
    }

    pub fn with_viewer() -> (Self, Viewer) {
        let slot = Arc::default();
        let journal = Self::new(Some(Arc::clone(&slot)));
        (journal, Viewer(slot))
    }

    pub fn records(&self) -> &[u32] {
        &self.ids[..self.count as usize]
    }

    /// Accept a whole numbered batch or leave the journal untouched.
    pub fn append(&mut self, batch: &Batch) -> Result<(), Rejected> {
        let next = self.count + BATCH;
        let Some(destination) = self.ids.get_mut(self.count as usize..next as usize) else {
            return Err(Rejected::Full);
        };
        if batch.iter().copied().ne(self.count + 1..=next) {
            return Err(Rejected::OutOfOrder);
        }
        // The producer owns the data. Publish the prefix only if the viewer
        // still exists. An unpublished suffix is never readable via records().
        destination.copy_from_slice(batch);
        let wake = if let Some(slot) = &self.slot {
            let mut state = slot.lock().map_err(|_| Rejected::Closed)?;
            if state.closed {
                return Err(Rejected::Closed);
            }
            state.pending = Some(Snapshot {
                processed: next,
                updates: state.consumed + 1,
            });
            state.waiter.take()
        } else {
            None
        };
        self.count = next;
        // Waking may re-enter the consumer. Never hold the slot lock here.
        if let Some(waiter) = wake {
            waiter.wake();
        }
        Ok(())
    }

    pub fn pending(&self) -> Result<bool, Rejected> {
        let Some(slot) = &self.slot else {
            return Ok(false);
        };
        Ok(slot.lock().map_err(|_| Rejected::Closed)?.pending.is_some())
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        if let Some(slot) = self.slot.take() {
            let waiter = {
                let mut state = slot.lock().unwrap_or_else(|poison| poison.into_inner());
                state.closed = true;
                state.waiter.take()
            };
            if let Some(waiter) = waiter {
                waiter.wake();
            }
        }
    }
}

impl Viewer {
    pub async fn next_snapshot(&mut self) -> Option<Snapshot> {
        poll_fn(|cx| {
            let Ok(mut state) = self.0.lock() else {
                return Poll::Ready(None);
            };
            if let Some(snapshot) = state.pending.take() {
                state.consumed += 1;
                return Poll::Ready(Some(snapshot));
            }
            if state.closed {
                return Poll::Ready(None);
            }
            state.waiter = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }
}

impl Drop for Viewer {
    fn drop(&mut self) {
        let mut state = self.0.lock().unwrap_or_else(|poison| poison.into_inner());
        state.closed = true;
        state.waiter = None;
    }
}
