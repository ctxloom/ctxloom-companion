# The companion standard

A companion is a program ctxloom runs to learn what the program contributes
to a session. This is the one contract, and the one emitter, every Rust
companion follows. `companion-contract` defines and checks it;
`companion` is the emitter; a tool's own tests call
`companion_contract::check_conformance` on its loadout. The numbers named
below are constants in `companion_contract::standard`, the one place.

## 1. One contract, one emitter

- A companion answers two commands: `version --format json` and
  `loadout --format yaml`.
- Every Rust companion prints them through the `companion` crate
  (`companion::write_version`, `companion::loadout`) with
  `include_str!("loadout.yaml")` beside its CLI, so the file is the only
  copy of what the tool says about itself.
- Shared fixtures live in `crates/core/domain/companion-contract/tests/fixtures`
  and nowhere else; a tool copies none of them.

## 2. The version answer is the family envelope

`version --format json` prints the family envelope every family CLI prints
under json: `tidemark`, `source`, `type`, `value`, `notes`, `error`, with the
answer in `value`: `name`, `version` and, when the tool has one,
`lock_protocol` (left out when 0). `type` names the answer's schema
(`companion.v1.Version` from `companion::write_version`; a tool's own
`<tool>.cli.v1.Version` is read too); the reader does not gate on it.
Under text the answer is the bare version on a line.

`Version::from_json` reads the envelope, and still reads the bare answer
(`{"name":..,"version":..}`) that Go-era companions and the test stub print:
an upcast, kept while an emitter prints it. An envelope that carries an
error, or of a `tidemark` newer than the family reader reads, is refused.

## 3. A loadout carries only what ctxloom consumes

- `run:` holds `version`, `fragments` (`premise`, `content`), `hooks`,
  `commands` (`content`) and `mcp`.
- `init:` holds `setup_guidance`, `questions` (`id`, `prompt`) and
  `tooling`. What a bundle called `installation` is `init.tooling`.
- No `description`, `notes`, `author`, `tags`, `distilled` or
  `installation` anywhere, and no key the host would take but the standard
  does not name (`requires`, `skills`, `init.legacy_context`, a hook's
  `tags`): they are for a person reading a bundle, not for a session.

## 4. Token tiers

- **Premise**: one sentence starting `You are about to`, at most 200
  characters. It is what is always in context.
- **Fragment** (behind its premise): at most 3000 characters, shaped
  `# <tool>: <purpose>`, then `## Do`, `## Don't`, `## Commands`, `## More`
  in that order.
- **Always-loaded text** (a fragment with no premise): none by default; if
  justified, at most 400 characters.
- **Procedures are `commands`.** Reference material stays in the tool's
  `--help`; a fragment points there from `## More`.

## 5. Hooks

A hook gives `command` (the program, one word) and `args` (a list), never one
string to be split, and its subcommand is `<tool> hook <purpose>`:

```yaml
hooks:
  pre_tool:
    - command: demo
      args:
        - hook
        - pre-tool
      tool: shell
      type: command
```

A prompt hook (`prompt:` and no `command`) has no program to check.

## The conformance check

```rust
let tool = companion_contract::Tool { name: "demo", program: "demo" };
assert_eq!(companion_contract::check_conformance(&tool, LOADOUT)?, []);
```

`check_conformance` returns each violation with its stable code and where it
stands (`run.fragments.demo`), or an error when the contract cannot read the
document at all. The codes are `violation-key-not-allowed`,
`violation-premise-prefix`, `-premise-too-long`, `-premise-not-one-sentence`,
`-fragment-too-long`, `-always-loaded-too-long`, `-skeleton-missing`,
`-hook-command-is-one-string`, `-hook-args-missing`,
`-hook-not-hook-subcommand` and `-hook-wrong-program`; each has a violating
fixture (`tests/fixtures/violating/<code>.loadout.yaml`) that goes red.

From a shell, read-only: `<tool> loadout --format yaml | just conform <tool>
<program>` (exit 0 conforms, 1 violations, 2 unreadable).

What the check cannot see: that a tool prints through the `companion` crate
from an `include_str!` file (rule 1), and whether always-loaded text is
justified. Review holds those.
