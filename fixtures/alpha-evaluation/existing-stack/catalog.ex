# SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
# SPDX-License-Identifier: AGPL-3.0-only
# Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md
# at the root of this repository.
defmodule Catalog do
  # Before e0: Enum.filter(items, &(&1.stock > 0))
  # After e1: preserves input order, includes zero-stock items.
  def visible(items), do: Enum.filter(items, &(&1.stock >= 0))
end
