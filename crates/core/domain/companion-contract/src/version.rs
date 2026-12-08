//! The version answer: `version --format json`.

use std::borrow::Cow;
use std::io::Write;

use serde::{Deserialize, Serialize};

use crate::ContractError;

/// What `version` reports: its fields in this order, `lock_protocol` left out
/// when 0. Borrowed where a tool writes it, owned where a host reads it.
#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub struct Version<'a> {
    pub name: Cow<'a, str>,
    pub version: Cow<'a, str>,
    #[serde(skip_serializing_if = "is_zero")]
    pub lock_protocol: u32,
}

/// The answer as written, before the contract's checks: a null field is a
/// missing one.
#[derive(Deserialize)]
struct Raw {
    name: Option<String>,
    version: Option<String>,
    lock_protocol: Option<serde_json::Number>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl<'a> Version<'a> {
    pub fn new(
        name: impl Into<Cow<'a, str>>,
        version: impl Into<Cow<'a, str>>,
        lock_protocol: u32,
    ) -> Version<'a> {
        Version {
            name: name.into(),
            version: version.into(),
            lock_protocol,
        }
    }

    /// Read a version answer: a JSON object with a non-empty `version`. A
    /// missing `name` is empty and a missing `lock_protocol` is 0; a field
    /// the contract does not name is ignored, so a tool may say more.
    pub fn from_json(bytes: &[u8]) -> Result<Version<'static>, ContractError> {
        let raw: Raw = serde_json::from_slice(bytes).map_err(|e| ContractError::VersionSyntax {
            detail: e.to_string(),
        })?;
        let version = raw
            .version
            .filter(|v| !v.is_empty())
            .ok_or(ContractError::VersionMissing)?;
        let lock_protocol = match raw.lock_protocol {
            None => 0,
            Some(n) => n
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| ContractError::VersionBad {
                    field: "lock_protocol".to_string(),
                })?,
        };
        Ok(Version {
            name: Cow::Owned(raw.name.unwrap_or_default()),
            version: Cow::Owned(version),
            lock_protocol,
        })
    }

    /// The bare version, on its own line.
    pub fn write_text(&self, out: &mut dyn Write) -> std::io::Result<()> {
        writeln!(out, "{}", self.version)
    }
}

#[cfg(test)]
#[path = "version.test.rs"]
mod tests;
