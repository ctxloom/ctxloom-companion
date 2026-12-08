//! The companion contract: what a host program reads from a tool it runs to
//! learn what the tool contributes. Two commands make it:
//!
//! - `version --format json`: the tool's `name`, `version` and, when it has
//!   one, its `lock_protocol`, in that order ([`Version`], the answer the
//!   `companion-contract` crate defines and a host reads).
//! - `loadout --format yaml`: the tool's loadout, a YAML document the tool
//!   owns and this crate prints verbatim ([`loadout`]). yaml is the only
//!   format it is printed in; asking for another is refused.
//!
//! The document's contents are the tool's: this crate neither reads nor
//! checks them. The contract's reader (`companion_contract::parse_loadout`)
//! is what a tool's own tests hold its document to.

use std::io::Write;
use std::str::FromStr;

use presentation::{Envelope, Format, Typed, UnknownFormat};
use serde::Serialize;

mod error;

#[cfg(any(test, feature = "test-support"))]
pub use error::diagnostic_samples;
pub use error::{LoadoutError, DOCS, EN_US, LOCALES};

/// A `--format` value as the companion commands read it: one of
/// presentation's formats, or `yaml`, which only `loadout` speaks.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Asked {
    Format(Format),
    Yaml,
}

impl FromStr for Asked {
    type Err = UnknownFormat;

    fn from_str(value: &str) -> Result<Asked, UnknownFormat> {
        match value {
            "yaml" => Ok(Asked::Yaml),
            other => other.parse().map(Asked::Format),
        }
    }
}

/// What `version` reports, as a tool prints it: the contract's answer
/// ([`companion_contract::Version`], which a host reads).
#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(transparent)]
pub struct Version<'a>(companion_contract::Version<'a>);

impl<'a> Version<'a> {
    /// The answer of a tool called `name` at `version`; a `lock_protocol` of
    /// 0 is left out of the JSON.
    pub fn new(name: &'a str, version: &'a str, lock_protocol: u32) -> Version<'a> {
        Version(companion_contract::Version::new(
            name,
            version,
            lock_protocol,
        ))
    }
}

/// Print the answer to `version --format <format>` as `program`: the bare
/// version on a line under text, the family envelope around the answer
/// under json.
pub fn write_version(
    out: &mut dyn Write,
    format: Format,
    program: &str,
    version: &Version<'_>,
) -> std::io::Result<()> {
    match format {
        Format::Text => version.0.write_text(out),
        _ => presentation::write_json(out, &Envelope::answer(program, version, &[])),
    }
}

impl Typed for Version<'_> {
    const TYPE: &'static str = companion_contract::VERSION_TYPE;
}

/// Print `document`, the tool's loadout, to `out` as it is (comments and
/// all), unless a format other than yaml was asked for: then nothing is
/// printed and the request is refused. No `--format` at all is yaml.
pub fn loadout(
    asked: Option<Asked>,
    document: &str,
    out: &mut dyn Write,
) -> Result<(), LoadoutError> {
    if let Some(Asked::Format(format)) = asked {
        return Err(LoadoutError::Format {
            format: format.name().to_string(),
        });
    }
    out.write_all(document.as_bytes())
        .map_err(|e| LoadoutError::Output {
            detail: e.to_string(),
        })
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
