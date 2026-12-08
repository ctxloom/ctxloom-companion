//! The companion standard's conformance check: what a tool's own tests call
//! on its loadout.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic};

use crate::loadout::read;
use crate::{parse_loadout, standard, ContractError, Value};

/// The tool a loadout is checked as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tool<'a> {
    /// Its name: the title of every fragment is `# <name>: <purpose>`.
    pub name: &'a str,
    /// The program its hooks run: a hook's `command`.
    pub program: &'a str,
}

/// One way a loadout breaks the standard.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Violation {
    KeyNotAllowed {
        path: String,
        key: String,
    },
    PremisePrefix {
        path: String,
    },
    PremiseTooLong {
        path: String,
        chars: u64,
        max: u64,
    },
    PremiseNotOneSentence {
        path: String,
    },
    FragmentTooLong {
        path: String,
        chars: u64,
        max: u64,
    },
    AlwaysLoadedTooLong {
        path: String,
        chars: u64,
        max: u64,
    },
    SkeletonMissing {
        path: String,
        part: String,
    },
    HookCommandIsOneString {
        path: String,
    },
    HookArgsMissing {
        path: String,
    },
    HookNotHookSubcommand {
        path: String,
    },
    HookWrongProgram {
        path: String,
        command: String,
        program: String,
    },
}

impl Violation {
    /// Where in the document it is, as a dotted path (`run.fragments.demo`).
    pub fn path(&self) -> &str {
        match self {
            Violation::KeyNotAllowed { path, .. }
            | Violation::PremisePrefix { path }
            | Violation::PremiseTooLong { path, .. }
            | Violation::PremiseNotOneSentence { path }
            | Violation::FragmentTooLong { path, .. }
            | Violation::AlwaysLoadedTooLong { path, .. }
            | Violation::SkeletonMissing { path, .. }
            | Violation::HookCommandIsOneString { path }
            | Violation::HookArgsMissing { path }
            | Violation::HookNotHookSubcommand { path }
            | Violation::HookWrongProgram { path, .. } => path,
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl std::error::Error for Violation {}

impl Diagnostic for Violation {
    fn code(&self) -> &str {
        match self {
            Violation::KeyNotAllowed { .. } => code!("violation-key-not-allowed"),
            Violation::PremisePrefix { .. } => code!("violation-premise-prefix"),
            Violation::PremiseTooLong { .. } => code!("violation-premise-too-long"),
            Violation::PremiseNotOneSentence { .. } => code!("violation-premise-not-one-sentence"),
            Violation::FragmentTooLong { .. } => code!("violation-fragment-too-long"),
            Violation::AlwaysLoadedTooLong { .. } => code!("violation-always-loaded-too-long"),
            Violation::SkeletonMissing { .. } => code!("violation-skeleton-missing"),
            Violation::HookCommandIsOneString { .. } => {
                code!("violation-hook-command-is-one-string")
            }
            Violation::HookArgsMissing { .. } => code!("violation-hook-args-missing"),
            Violation::HookNotHookSubcommand { .. } => code!("violation-hook-not-hook-subcommand"),
            Violation::HookWrongProgram { .. } => code!("violation-hook-wrong-program"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        let path: (&str, Arg) = ("path", self.path().into());
        match self {
            Violation::KeyNotAllowed { key, .. } => vec![path, ("key", key.as_str().into())],
            Violation::PremiseTooLong { chars, max, .. }
            | Violation::FragmentTooLong { chars, max, .. }
            | Violation::AlwaysLoadedTooLong { chars, max, .. } => {
                vec![path, ("chars", (*chars).into()), ("max", (*max).into())]
            }
            Violation::SkeletonMissing { part, .. } => vec![path, ("part", part.as_str().into())],
            Violation::HookWrongProgram {
                command, program, ..
            } => vec![
                path,
                ("command", command.as_str().into()),
                ("program", program.as_str().into()),
            ],
            _ => vec![path],
        }
    }
}

/// Hold `loadout`, as printed by `<tool> loadout --format yaml`, to the
/// companion standard: the violations, empty when it conforms. A document
/// the contract cannot read is an error, not a pass.
pub fn check_conformance(tool: &Tool<'_>, loadout: &str) -> Result<Vec<Violation>, ContractError> {
    parse_loadout(loadout)?;
    let root = read(loadout)?;
    let mut found = Vec::new();
    if let Value::Map(top) = &root {
        keys("(document)", top, &standard::TOP_KEYS, &mut found);
    }
    if let Some(Value::Map(run)) = root.get("run") {
        check_run(tool, run, &mut found);
    }
    if let Some(Value::Map(init)) = root.get("init") {
        check_init(init, &mut found);
    }
    Ok(found)
}

/// Each key of `entries` that is not in `allowed`.
fn keys(path: &str, entries: &[(String, Value)], allowed: &[&str], found: &mut Vec<Violation>) {
    found.extend(
        entries
            .iter()
            .filter(|(key, _)| !allowed.contains(&key.as_str()))
            .map(|(key, _)| Violation::KeyNotAllowed {
                path: path.to_string(),
                key: key.clone(),
            }),
    );
}

/// The entries of a mapping section, or none where it is anything else.
fn entries(value: Option<&Value>) -> &[(String, Value)] {
    value.and_then(Value::as_map).unwrap_or_default()
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn chars(text: &str) -> u64 {
    text.chars().count() as u64
}

fn check_run(tool: &Tool<'_>, run: &[(String, Value)], found: &mut Vec<Violation>) {
    keys("run", run, &standard::RUN_KEYS, found);
    let section = |name: &str| run.iter().find(|(k, _)| k == name).map(|(_, v)| v);
    for (name, fragment) in entries(section("fragments")) {
        check_fragment(tool, &format!("run.fragments.{name}"), fragment, found);
    }
    for (name, command) in entries(section("commands")) {
        keys(
            &format!("run.commands.{name}"),
            entries(Some(command)),
            &standard::COMMAND_KEYS,
            found,
        );
    }
    for (name, server) in entries(section("mcp")) {
        keys(
            &format!("run.mcp.{name}"),
            entries(Some(server)),
            &standard::MCP_KEYS,
            found,
        );
    }
    let hooks = entries(section("hooks"));
    keys("run.hooks", hooks, &standard::HOOK_EVENTS, found);
    for (event, list) in hooks {
        for (i, hook) in list.as_seq().unwrap_or_default().iter().enumerate() {
            check_hook(tool, &format!("run.hooks.{event}[{i}]"), hook, found);
        }
    }
}

fn check_init(init: &[(String, Value)], found: &mut Vec<Violation>) {
    keys("init", init, &standard::INIT_KEYS, found);
    let questions = init.iter().find(|(k, _)| k == "questions").map(|(_, v)| v);
    for question in questions.and_then(Value::as_seq).unwrap_or_default() {
        keys(
            "init.questions[]",
            entries(Some(question)),
            &standard::QUESTION_KEYS,
            found,
        );
    }
}

fn check_fragment(tool: &Tool<'_>, path: &str, fragment: &Value, found: &mut Vec<Violation>) {
    keys(
        path,
        entries(Some(fragment)),
        &standard::FRAGMENT_KEYS,
        found,
    );
    let premise = text(fragment, "premise");
    let content = text(fragment, "content");
    let (path_owned, size) = (path.to_string(), chars(&content));
    if premise.trim().is_empty() {
        if size > standard::ALWAYS_LOADED_MAX_CHARS as u64 {
            found.push(Violation::AlwaysLoadedTooLong {
                path: path_owned,
                chars: size,
                max: standard::ALWAYS_LOADED_MAX_CHARS as u64,
            });
        }
        return;
    }
    check_premise(path, premise.trim(), found);
    if size > standard::FRAGMENT_MAX_CHARS as u64 {
        found.push(Violation::FragmentTooLong {
            path: path_owned.clone(),
            chars: size,
            max: standard::FRAGMENT_MAX_CHARS as u64,
        });
    }
    if let Some(part) = missing_skeleton_part(tool, &content) {
        found.push(Violation::SkeletonMissing {
            path: path_owned,
            part,
        });
    }
}

fn check_premise(path: &str, premise: &str, found: &mut Vec<Violation>) {
    let path = path.to_string();
    if !premise.starts_with(standard::PREMISE_PREFIX) {
        found.push(Violation::PremisePrefix { path: path.clone() });
    }
    if chars(premise) > standard::PREMISE_MAX_CHARS as u64 {
        found.push(Violation::PremiseTooLong {
            path: path.clone(),
            chars: chars(premise),
            max: standard::PREMISE_MAX_CHARS as u64,
        });
    }
    if !one_sentence(premise) {
        found.push(Violation::PremiseNotOneSentence { path });
    }
}

/// No sentence end, or line break, with more text after it.
fn one_sentence(premise: &str) -> bool {
    let mut seen = premise.chars().peekable();
    while let Some(c) = seen.next() {
        let ends = matches!(c, '.' | '!' | '?') && seen.peek().is_some_and(|n| n.is_whitespace());
        if (ends || c == '\n') && seen.clone().any(|rest| !rest.is_whitespace()) {
            return false;
        }
    }
    true
}

/// The first part of the skeleton `content` lacks: the title, then each
/// section heading after the one before it.
fn missing_skeleton_part(tool: &Tool<'_>, content: &str) -> Option<String> {
    let mut lines = content
        .lines()
        .map(str::trim_end)
        .skip_while(|l| l.is_empty());
    let title = format!("# {}: ", tool.name);
    match lines.next() {
        Some(first) if first.starts_with(&title) && first.len() > title.len() => {}
        _ => return Some(format!("{title}<purpose>")),
    }
    standard::SKELETON_SECTIONS
        .iter()
        .find(|section| !lines.any(|line| line == **section))
        .map(|section| (*section).to_string())
}

fn check_hook(tool: &Tool<'_>, path: &str, hook: &Value, found: &mut Vec<Violation>) {
    keys(path, entries(Some(hook)), &standard::HOOK_KEYS, found);
    if hook.get("prompt").is_some() && hook.get("command").is_none() {
        return;
    }
    let path = path.to_string();
    let command = text(hook, "command");
    if command.contains(char::is_whitespace) {
        found.push(Violation::HookCommandIsOneString { path });
        return;
    }
    if command != tool.program {
        found.push(Violation::HookWrongProgram {
            path: path.clone(),
            command,
            program: tool.program.to_string(),
        });
    }
    let Some(args) = hook.get("args").and_then(Value::as_seq) else {
        found.push(Violation::HookArgsMissing { path });
        return;
    };
    let word = |i: usize| args.get(i).and_then(Value::as_str).unwrap_or_default();
    if word(0) != standard::HOOK_SUBCOMMAND || word(1).is_empty() {
        found.push(Violation::HookNotHookSubcommand { path });
    }
}

/// One value of every violation, for the catalog test.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn violation_samples() -> Vec<Box<dyn Diagnostic>> {
    let at = |p: &str| p.to_string();
    vec![
        Box::new(Violation::KeyNotAllowed {
            path: at("run"),
            key: at("description"),
        }),
        Box::new(Violation::PremisePrefix {
            path: at("run.fragments.demo"),
        }),
        Box::new(Violation::PremiseTooLong {
            path: at("run.fragments.demo"),
            chars: 201,
            max: 200,
        }),
        Box::new(Violation::PremiseNotOneSentence {
            path: at("run.fragments.demo"),
        }),
        Box::new(Violation::FragmentTooLong {
            path: at("run.fragments.demo"),
            chars: 3001,
            max: 3000,
        }),
        Box::new(Violation::AlwaysLoadedTooLong {
            path: at("run.fragments.note"),
            chars: 401,
            max: 400,
        }),
        Box::new(Violation::SkeletonMissing {
            path: at("run.fragments.demo"),
            part: at("## Commands"),
        }),
        Box::new(Violation::HookCommandIsOneString {
            path: at("run.hooks.pre_tool[0]"),
        }),
        Box::new(Violation::HookArgsMissing {
            path: at("run.hooks.pre_tool[0]"),
        }),
        Box::new(Violation::HookNotHookSubcommand {
            path: at("run.hooks.pre_tool[0]"),
        }),
        Box::new(Violation::HookWrongProgram {
            path: at("run.hooks.pre_tool[0]"),
            command: at("other-tool"),
            program: at("demo"),
        }),
    ]
}

#[cfg(test)]
#[path = "conformance.test.rs"]
mod tests;
