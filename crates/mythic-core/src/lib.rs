// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Provider- and UI-independent application domain boundary.
//!
//! Domain contracts belong to their owning alpha features. This foundation leaves
//! the boundary empty rather than inventing task, authority or storage semantics.
//! The import smoke test runs without GPUI, a display, project data or credentials:
//!
//! ```
//! use mythic_core as _;
//! ```
