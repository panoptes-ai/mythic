// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md
// at the root of this repository.

// Before revision n0: pub fn visible(stock: u32) -> bool { true }
// After revision n1: accepted D1 hides unavailable stock.
pub fn visible(stock: u32) -> bool { stock > 0 }

#[test]
fn unavailable_stock_is_hidden() { assert!(!visible(0)); }
#[test]
fn available_stock_is_visible() { assert!(visible(1)); }
