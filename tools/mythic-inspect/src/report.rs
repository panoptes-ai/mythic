// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.
use serde::Serialize;
use serde_json::{Value, json};
use std::fmt::{self, Display};

#[derive(Serialize)]
pub struct Finding {
    pub code: &'static str,
    path: String,
    #[serde(flatten)]
    fields: Value,
}

impl Finding {
    pub fn new(code: &'static str, path: impl Into<String>, fields: Value) -> Self {
        Self {
            code,
            path: path.into(),
            fields,
        }
    }
}

impl From<&'static str> for Finding {
    fn from(code: &'static str) -> Self {
        Self::new(code, "", json!({}))
    }
}

#[derive(Serialize)]
pub struct Report {
    pub valid: bool,
    pub results: Vec<Finding>,
}

impl Report {
    pub fn reject(&mut self, error: Finding) {
        self.valid = false;
        self.results.push(error);
    }
}

impl Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.valid { "Valid" } else { "Invalid" })?;
        for row in &self.results {
            write!(f, "\n${}  {}", row.path, row.code.replace('_', " "))?;
            if let Some(fields) = row.fields.as_object() {
                for (name, value) in fields {
                    write!(f, "  {name}={value}")?;
                }
            }
        }
        Ok(())
    }
}
