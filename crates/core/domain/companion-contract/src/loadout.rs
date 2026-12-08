//! The loadout document: what a tool prints for `loadout --format yaml`. One
//! document with two sections of different lifecycles: `run:`, a bundle the
//! host consumes every session, and `init:`, typed fields consumed once at
//! setup.
//!
//! Tolerant of keys, strict of structure: a key the contract does not model
//! is skipped and reported in [`Loadout::unknown`], so a tool that adds a
//! field does not lose its loadout to a host that does not know it yet; a
//! value of the wrong shape, a section that is no mapping and text that is
//! no YAML are refused. A document with neither section contributes nothing
//! and fails loudly.
//!
//! The `run:` section is the host's bundle format. The contract holds it as
//! the parsed tree and checks only that it is a mapping; the host judges its
//! keys and values.

use angzarr_yaml::Value;

use crate::ContractError;

pub use crate::standard::{QUESTION_KEYS, TOP_KEYS};

/// The fields of the `init:` section the reader accepts: the standard's
/// ([`crate::standard::INIT_KEYS`]) and `legacy_context`, which a host reads
/// but a conforming loadout does not carry.
pub const INIT_KEYS: [&str; 4] = ["legacy_context", "questions", "setup_guidance", "tooling"];

/// A tool's advertised loadout.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Loadout {
    /// The `run:` section as parsed, a mapping; none where the document
    /// declares none (or a null one).
    pub run: Option<Value>,
    /// The `init:` section; zero where the document declares none.
    pub init: Init,
    /// The keys the contract's levels (the top, `init`, a question) have
    /// that it does not know, in document order. The `run:` section's own
    /// keys are the host's to judge.
    pub unknown: Vec<UnknownKey>,
}

/// The setup-time half of a loadout, every field read by name.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Init {
    /// Text spliced into the init prompt after the built-in body.
    pub setup_guidance: String,
    /// The tools the tool's content needs where agents run.
    pub tooling: String,
    /// Where the tool's pre-existing project context lives.
    pub legacy_context: Vec<String>,
    /// What init should put to the human on the tool's behalf.
    pub questions: Vec<Question>,
}

impl Init {
    /// Whether the section declares nothing at all.
    pub fn is_zero(&self) -> bool {
        self.setup_guidance.is_empty()
            && self.tooling.is_empty()
            && self.legacy_context.is_empty()
            && self.questions.is_empty()
    }
}

/// One question a tool asks init to put to the human.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Question {
    /// Keys the answer; stable across the tool's releases.
    pub id: String,
    /// The question as the human sees it.
    pub prompt: String,
}

/// A key of a loadout the contract does not know, and skipped.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UnknownKey {
    /// Where it stands: `the top level`, `init` or `init.questions[]`.
    pub site: String,
    /// The key as written.
    pub key: String,
}

/// Read a loadout document.
pub fn parse_loadout(text: &str) -> Result<Loadout, ContractError> {
    let root = read(text)?;
    let sections = match &root {
        Value::Null => &[][..],
        Value::Map(entries) => entries,
        other => {
            return Err(shape(
                "(document)",
                format!("expected a mapping at the top level, found {}", kind(other)),
            ))
        }
    };
    let mut unknown = Vec::new();
    note_unknown(sections, "the top level", &TOP_KEYS, &mut unknown);
    let init = match root.get("init") {
        Some(value) => init_of(value, &mut unknown)?,
        None => Init::default(),
    };
    let run = match root.get("run") {
        None | Some(Value::Null) => None,
        Some(run @ Value::Map(_)) => Some(run.clone()),
        Some(other) => {
            return Err(shape(
                "run",
                format!("expected a mapping, found {}", kind(other)),
            ))
        }
    };
    if run.is_none() && init.is_zero() {
        return Err(ContractError::LoadoutEmpty {
            bytes: text.len() as u64,
        });
    }
    Ok(Loadout { run, init, unknown })
}

/// Parse the YAML. A document start (`---`, the first thing in the text) is
/// the one marker taken in stride; its line is blanked so that every line
/// keeps its number.
pub(crate) fn read(text: &str) -> Result<Value, ContractError> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    let first = lines.iter().position(|line| {
        let t = line.trim();
        !t.is_empty() && !t.starts_with('#')
    });
    if let Some(i) = first.filter(|i| lines[*i].trim_end() == "---") {
        lines[i] = "";
    }
    angzarr_yaml::parse(&lines.join("\n")).map_err(|e| ContractError::LoadoutSyntax {
        line: e.line as u64,
        cause: coded_diagnostic::Diagnostic::code(&e).to_string(),
    })
}

fn init_of(value: &Value, unknown: &mut Vec<UnknownKey>) -> Result<Init, ContractError> {
    let entries = match value {
        Value::Null => return Ok(Init::default()),
        Value::Map(entries) => entries,
        other => {
            return Err(shape(
                "init",
                format!("expected a mapping, found {}", kind(other)),
            ))
        }
    };
    note_unknown(entries, "init", &INIT_KEYS, unknown);
    let scalar = |key: &str| match value.get(key) {
        Some(v) => string(v).map_err(|detail| shape(format!("init.{key}"), detail)),
        None => Ok(String::new()),
    };
    let legacy_context = match value.get("legacy_context") {
        Some(v) => string_list(v).map_err(|detail| shape("init.legacy_context", detail))?,
        None => Vec::new(),
    };
    let questions = match value.get("questions") {
        Some(v) => questions_of(v, unknown)?,
        None => Vec::new(),
    };
    Ok(Init {
        setup_guidance: scalar("setup_guidance")?,
        tooling: scalar("tooling")?,
        legacy_context,
        questions,
    })
}

fn questions_of(
    value: &Value,
    unknown: &mut Vec<UnknownKey>,
) -> Result<Vec<Question>, ContractError> {
    let items = match value {
        Value::Null => return Ok(Vec::new()),
        Value::Seq(items) => items,
        other => {
            return Err(shape(
                "init.questions",
                format!("expected a list, found {}", kind(other)),
            ))
        }
    };
    items
        .iter()
        .map(|item| {
            let Value::Map(entries) = item else {
                return Err(shape(
                    "init.questions[]",
                    format!("expected a mapping, found {}", kind(item)),
                ));
            };
            note_unknown(entries, "init.questions[]", &QUESTION_KEYS, unknown);
            let field = |key: &str| match item.get(key) {
                Some(v) => string(v).map_err(|d| shape(format!("init.questions[].{key}"), d)),
                None => Ok(String::new()),
            };
            Ok(Question {
                id: field("id")?,
                prompt: field("prompt")?,
            })
        })
        .collect()
}

/// Notes each key of `entries` that is not in `valid`.
fn note_unknown(
    entries: &[(String, Value)],
    site: &str,
    valid: &[&str],
    unknown: &mut Vec<UnknownKey>,
) {
    unknown.extend(
        entries
            .iter()
            .filter(|(key, _)| !valid.contains(&key.as_str()))
            .map(|(key, _)| UnknownKey {
                site: site.to_string(),
                key: key.clone(),
            }),
    );
}

/// A string: a null is empty, a collection is refused. A scalar is its text,
/// with no type coercion.
fn string(value: &Value) -> Result<String, String> {
    match value {
        Value::Null => Ok(String::new()),
        Value::Scalar(s) => Ok(s.clone()),
        other => Err(format!("expected a string, found {}", kind(other))),
    }
}

/// A list of strings: a null is none, a null entry is the empty string.
fn string_list(value: &Value) -> Result<Vec<String>, String> {
    match value {
        Value::Null => Ok(Vec::new()),
        Value::Seq(items) => items.iter().map(string).collect(),
        other => Err(format!("expected a list, found {}", kind(other))),
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Scalar(_) => "a string",
        Value::Seq(_) => "a list",
        Value::Map(_) => "a mapping",
    }
}

fn shape(path: impl Into<String>, detail: impl Into<String>) -> ContractError {
    ContractError::LoadoutShape {
        path: path.into(),
        detail: detail.into(),
    }
}

#[cfg(test)]
#[path = "loadout.test.rs"]
mod tests;
