//! The companion contract's wire types: what a host reads from a tool it runs
//! to learn what the tool contributes. The tool side (printing these) is the
//! `companion` crate; the host side (reading them) uses this one, so the
//! contract is defined once.
//!
//! - [`Version`]: the answer to `version --format json`, the family envelope
//!   around it (the bare answer is the old shape, still read).
//! - [`Loadout`]: the document printed by `loadout --format yaml`, read by
//!   [`parse_loadout`]. Its `init:` section is typed here; its `run:` section
//!   is the host's own bundle format and stays a [`Value`] this crate only
//!   checks to be a mapping.
//!
//! What a host does with an answer (which protocol is old enough to refuse,
//! how a loadout's bundle is merged) is the host's policy, not this crate's.

mod conformance;
mod error;
mod loadout;
pub mod standard;
mod version;

pub use coded_diagnostic::Diagnostic;
pub use conformance::{check_conformance, Tool, Violation};
#[cfg(any(test, feature = "test-support"))]
pub use error::diagnostic_samples;
pub use error::{ContractError, DOCS, EN_US, LOCALES};
pub use loadout::{
    parse_loadout, Init, Loadout, Question, UnknownKey, INIT_KEYS, QUESTION_KEYS, TOP_KEYS,
};
pub use version::{Version, VERSION_TYPE};

/// The YAML tree of the family's one reader, which a loadout's `run:` section
/// is handed to the host as.
pub use angzarr_yaml::Value;
