// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md.

//! Compare immutable RUN-02 identities with an independent read of managed history.
use mythic_workspace::{Commit, Inputs, Job};
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Exact object ID in the managed SHA-1 repository. Never used as an argument.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Revision([u8; 20]);

impl TryFrom<&str> for Revision {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self> {
        if value.len() != 40 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::Invalid);
        }
        let mut bytes = [0; 20];
        for (byte, pair) in bytes.iter_mut().zip(value.as_bytes().as_chunks::<2>().0) {
            *byte = u8::from_str_radix(str::from_utf8(pair).map_err(|_| Error::Invalid)?, 16)
                .map_err(|_| Error::Invalid)?;
        }
        if bytes == [0; 20] {
            return Err(Error::Invalid);
        }
        Ok(Self(bytes))
    }
}

impl TryFrom<&Commit> for Revision {
    type Error = Error;

    fn try_from(value: &Commit) -> Result<Self> {
        Self::try_from(value.id())
    }
}

impl std::fmt::Display for Revision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// Reviewed inputs, also used for the independently decoded commit message.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revisions {
    pub base: Revision,
    pub candidate: Revision,
    pub target: Revision,
}

impl TryFrom<&Inputs> for Revisions {
    type Error = Error;

    fn try_from(inputs: &Inputs) -> Result<Self> {
        Ok(Self {
            base: (&inputs.base).try_into()?,
            candidate: (&inputs.candidate).try_into()?,
            target: (&inputs.target).try_into()?,
        })
    }
}

/// Host observation of a result commit, including its actual ordered parents.
pub struct Integration {
    pub job: Job,
    pub inputs: Revisions,
    pub result: Revision,
    pub parents: [Revision; 2],
}

/// Read under exclusive custody from the correct managed repository. The task
/// ref must point directly to the reviewed candidate with the given single
/// parent. Walk main by first parents, newest first, through at least the base.
pub struct Target<'a> {
    pub main: Revision,
    pub first_parents: &'a [Revision],
    pub task_ref: Revision,
    pub candidate_job: Job,
    pub candidate_parent: Revision,
    pub integration: Option<Integration>,
}

/// Historical publication and what independent inspection can establish now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Publication {
    None,
    Retained,
    /// A matching integration is reachable, but no receipt was retained.
    Observed,
    Confirmed,
    Unknown,
}

impl Target<'_> {
    pub(crate) fn inspect(
        &self,
        job: Job,
        inputs: Revisions,
        result: Option<Revision>,
        received: bool,
    ) -> Publication {
        let chain = self.first_parents;
        if chain.len() > 4096
            || chain.first() != Some(&self.main)
            || self.task_ref != inputs.candidate
            || self.candidate_parent != inputs.base
            || self.candidate_job != job
        {
            return Publication::Unknown;
        }
        let Some(index) = chain.iter().position(|r| *r == inputs.target) else {
            return Publication::Unknown;
        };
        if !chain[index..].contains(&inputs.base) {
            return Publication::Unknown;
        }
        match (&self.integration, result) {
            (None, None) => Publication::Retained,
            (Some(commit), Some(id))
                if commit.job == job
                    && commit.inputs == inputs
                    && commit.result == id
                    && commit.parents == [inputs.target, inputs.candidate]
                    && chain[..index].last() == Some(&id) =>
            {
                if received {
                    Publication::Confirmed
                } else {
                    Publication::Observed
                }
            }
            _ => Publication::Unknown,
        }
    }
}
