//! The companion standard's numbers and names, in one place: what
//! [`check_conformance`](crate::check_conformance) holds a loadout to, and
//! what `docs/companion-standard.md` states.

/// What every premise starts with.
pub const PREMISE_PREFIX: &str = "You are about to";
/// The longest premise, in characters: one sentence.
pub const PREMISE_MAX_CHARS: usize = 200;
/// The longest fragment behind a premise, in characters.
pub const FRAGMENT_MAX_CHARS: usize = 3000;
/// The longest always-loaded fragment (one with no premise), in characters.
/// A tool has none by default.
pub const ALWAYS_LOADED_MAX_CHARS: usize = 400;

/// The headings a premised fragment holds after its `# <tool>: <purpose>`
/// title, in this order.
pub const SKELETON_SECTIONS: [&str; 4] = ["## Do", "## Don't", "## Commands", "## More"];

/// The program's subcommand under which every hook runs: `<tool> hook
/// <purpose>`.
pub const HOOK_SUBCOMMAND: &str = "hook";

/// Keys the host's bundle format has and a loadout does not carry: a
/// loadout is what ctxloom consumes, nothing about the tool for a person.
/// (`installation` is `init.tooling`.)
pub const RETIRED_KEYS: [&str; 6] = [
    "author",
    "description",
    "distilled",
    "installation",
    "notes",
    "tags",
];

/// The sections of a loadout.
pub const TOP_KEYS: [&str; 2] = ["init", "run"];
/// What `run:` may hold.
pub const RUN_KEYS: [&str; 5] = ["commands", "fragments", "hooks", "mcp", "version"];
/// What `init:` may hold.
pub const INIT_KEYS: [&str; 3] = ["questions", "setup_guidance", "tooling"];
/// What one `init.questions` entry may hold.
pub const QUESTION_KEYS: [&str; 2] = ["id", "prompt"];
/// What a fragment may hold: its premise and its content.
pub const FRAGMENT_KEYS: [&str; 2] = ["content", "premise"];
/// What a command may hold: its content, the procedure.
pub const COMMAND_KEYS: [&str; 1] = ["content"];
/// What an MCP server entry may hold.
pub const MCP_KEYS: [&str; 5] = ["args", "command", "env", "headers", "url"];
/// The events a hook may be on.
pub const HOOK_EVENTS: [&str; 8] = [
    "post_file_edit",
    "post_tool",
    "pre_shell",
    "pre_tool",
    "session_end",
    "session_start",
    "turn_end",
    "turn_start",
];
/// What one hook may hold.
pub const HOOK_KEYS: [&str; 9] = [
    "args",
    "async",
    "command",
    "order",
    "pre_tool_fallback",
    "prompt",
    "timeout",
    "tool",
    "type",
];
