// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md
// at the root of this repository.

// c0: retry budget = 2. A proposes 3; B independently proposes 0 from c0.
pub fn retry_budget() -> u8 { 3 }
#[test]
fn operator_limit_is_preserved() { assert!(retry_budget() <= 2); }
