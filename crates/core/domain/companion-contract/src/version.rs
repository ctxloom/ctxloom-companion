//! The version answer: `version --format json`.

use std::borrow::Cow;
use std::io::Write;

use serde::{Deserialize, Serialize};

use crate::ContractError;

/// The schema name an envelope's `type` carries for a version answer.
pub const VERSION_TYPE: &str = "companion.v1.Version";

/// What `version` reports: its fields in this order, `lock_protocol` left out
/// when 0. Borrowed where a tool writes it, owned where a host reads it.
#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub struct Version<'a> {
    pub name: Cow<'a, str>,
    pub version: Cow<'a, str>,
    #[serde(skip_serializing_if = "is_zero")]
    pub lock_protocol: u32,
}

fn syntax(e: serde_json::Error) -> ContractError {
    ContractError::VersionSyntax {
        detail: e.to_string(),
    }
}

/// The `value` of an envelope the family's reader reads, which must carry no
/// error.
fn envelope_value(document: serde_json::Value) -> Result<serde_json::Value, ContractError> {
    let envelope = diagnostic_read::Reader::new()
        .document(document)
        .ok_or(ContractError::VersionEnvelope)?;
    match envelope.error {
        Some(_) => Err(ContractError::VersionFailed),
        None if envelope.value.is_null() => Err(ContractError::VersionMissing),
        None => Ok(envelope.value),
    }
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

    /// Read a version answer: the family envelope around a JSON object with a
    /// non-empty `version`, or that object bare (the old shape). A
    /// missing `name` is empty and a missing `lock_protocol` is 0; a field
    /// the contract does not name is ignored, so a tool may say more.
    pub fn from_json(bytes: &[u8]) -> Result<Version<'static>, ContractError> {
        let document: serde_json::Value = serde_json::from_slice(bytes).map_err(syntax)?;
        // The envelope carries `tidemark`; an answer without it is the old
        // bare shape, still read.
        let answer = if document.get("tidemark").is_some() {
            envelope_value(document)?
        } else {
            document
        };
        let raw: Raw = serde_json::from_value(answer).map_err(syntax)?;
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
