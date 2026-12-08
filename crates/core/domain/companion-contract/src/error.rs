//! This crate's errors, and its catalog.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic};

/// This crate's en-US messages, under its package name (`coded_diagnostic::build`).
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

/// Where this crate's codes are documented: its page, an anchor to each.
pub const DOCS: (&str, coded_diagnostic::Docs) = (
    env!("CARGO_PKG_NAME"),
    coded_diagnostic::Docs::anchored(concat!(
        "https://github.com/ctxloom/ctxloom-companion/blob/main/docs/diagnostics/",
        env!("CARGO_PKG_NAME"),
        ".md"
    )),
);

/// This crate's catalogs by locale, under the same name.
pub const LOCALES: (&str, &[(&str, &str)]) = (
    env!("CARGO_PKG_NAME"),
    include!(concat!(env!("OUT_DIR"), "/locales.rs")),
);

/// Why a companion's answer is refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ContractError {
    /// The version answer is not a JSON object whose fields have the types
    /// the contract gives them.
    VersionSyntax { detail: String },
    /// The version answer has no `version`, or an empty or null one.
    VersionMissing,
    /// The answer is an envelope (it carries `tidemark`) of a version this
    /// reader does not read.
    VersionEnvelope,
    /// The answer is an envelope that carries an error: the tool did not
    /// answer.
    VersionFailed,
    /// A numeric field of the version answer is outside its range.
    VersionBad { field: String },
    /// The loadout text is not YAML the family's reader accepts.
    LoadoutSyntax { line: u64, cause: String },
    /// A loadout value has the wrong shape.
    LoadoutShape { path: String, detail: String },
    /// The loadout declares neither section, so it contributes nothing.
    LoadoutEmpty { bytes: u64 },
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl std::error::Error for ContractError {}

impl Diagnostic for ContractError {
    fn code(&self) -> &str {
        match self {
            ContractError::VersionSyntax { .. } => code!("version-syntax"),
            ContractError::VersionMissing => code!("version-missing"),
            ContractError::VersionEnvelope => code!("version-envelope"),
            ContractError::VersionFailed => code!("version-failed"),
            ContractError::VersionBad { .. } => code!("version-bad"),
            ContractError::LoadoutSyntax { .. } => code!("loadout-syntax"),
            ContractError::LoadoutShape { .. } => code!("loadout-shape"),
            ContractError::LoadoutEmpty { .. } => code!("loadout-empty"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            ContractError::VersionSyntax { detail } => vec![("detail", detail.as_str().into())],
            ContractError::VersionMissing
            | ContractError::VersionEnvelope
            | ContractError::VersionFailed => Vec::new(),
            ContractError::VersionBad { field } => vec![("field", field.as_str().into())],
            ContractError::LoadoutSyntax { line, cause } => {
                vec![("line", (*line).into()), ("cause", cause.as_str().into())]
            }
            ContractError::LoadoutShape { path, detail } => vec![
                ("path", path.as_str().into()),
                ("detail", detail.as_str().into()),
            ],
            ContractError::LoadoutEmpty { bytes } => vec![("bytes", (*bytes).into())],
        }
    }
}

/// One value of every error this crate defines, for the catalog test.
#[cfg(any(test, feature = "test-support"))]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    let mut samples: Vec<Box<dyn Diagnostic>> = vec![
        Box::new(ContractError::VersionSyntax {
            detail: "expected value at line 1".to_string(),
        }),
        Box::new(ContractError::VersionMissing),
        Box::new(ContractError::VersionEnvelope),
        Box::new(ContractError::VersionFailed),
        Box::new(ContractError::VersionBad {
            field: "lock_protocol".to_string(),
        }),
        Box::new(ContractError::LoadoutSyntax {
            line: 3,
            cause: "bad indent".to_string(),
        }),
        Box::new(ContractError::LoadoutShape {
            path: "init.tooling".to_string(),
            detail: "expected a string, found a list".to_string(),
        }),
        Box::new(ContractError::LoadoutEmpty { bytes: 12 }),
    ];
    samples.extend(crate::conformance::violation_samples());
    samples
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
