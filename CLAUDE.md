# Introduction

ctxloom-companion defines the companion contract once: what a tool prints for
`version --format json` and `loadout --format yaml` (the `companion` crate,
the tool side) and what the host reads (`companion-contract`, the wire types).
A host's policy about an answer stays in the host. Read
`docs/companion-standard.md` before touching a loadout rule, the version
envelope or a limit; it is the standard, this file is the working rules.

# Tech stack

- Rust, edition 2021; the toolchain is `rust-toolchain.toml` (rustup installs
  it), the minimum is `rust-version` in the root `Cargo.toml`.
- Dependencies are the lockfile's (`Cargo.lock`); rust-support
  (coded-diagnostic, presentation, exit-code, diagnostic-read) is pinned by
  full git rev in the root `Cargo.toml`, the one rev angzarr holds, so a lock
  holds one of each. angzarr-yaml, the family's one YAML reader, is pinned the
  same way.
- Tests: cargo-nextest through `just`; gates: rust-support's kit (`gates/`).

# Architecture

Every crate is `crates/<ring>/<role>/<crate>`; the path is the architecture,
held by `arch-rules.toml` (`just lint-arch`).

- `crates/core/domain/companion-contract`: pure. `Version`, `Loadout`,
  `parse_loadout`, `standard` (every limit and key list), `conformance`.
  No I/O, no clock, no env (`crates/core/clippy.toml`).
- `crates/adapters/driving/companion`: the emitter, over presentation.
- `crates/root/bin/companion-conform`: the check as a command.
- `docs/companion-standard.md`: the standard; `docs/diagnostics/`: one
  generated page per crate's codes.
- `gates/`, `scripts/`, `.ltk/`, `.github/`: rust-support's templates, copied
  (they are independent copies; see `gates/README.md`).

# Commands

- `just build`, `just lint`, `just test`: the gates; each prints one line on a
  pass and the extract on a failure, the full log in `target/logs/`.
- `just test-pkg <crate>...`: one crate's tests. `just fmt`, `just lint-deps`.
- `just regen-diagnostic-pages`: after any change to a `messages.ftl`.
- `<tool> loadout --format yaml | just conform <tool> <program>`: read-only
  conformance of a real loadout.
- `just mutants-staged` (by hand, needs cherenkov and GDB 14+): thresholds are
  in the `justfile`.
- Never run `cargo` for build or test directly; ltk sends it to `just`.

# Coding rules

- Tests first. A rule or a shape gets its failing test (and, for a
  conformance rule, its violating fixture) before the code. A test file is
  `foo.test.rs` beside `foo.rs`, included with `#[path]`.
- Every limit, key list and name the standard states is a constant in
  `companion_contract::standard`, used by the check and asserted by a test.
  Do not write a number or a key list anywhere else.
- A conformance rule is a `Violation` variant with a stable
  `companion-contract-violation-*` code, a catalog message with exactly its
  args, a sample in `violation_samples`, and a file in
  `tests/fixtures/violating/` named for it. The test that pairs samples with
  fixtures fails when one is missing.
- A wire shape is stored data: when one changes, the old shape keeps reading
  (`Version::from_json` reads the envelope and the bare answer) and a test
  reads the old shape from `tests/fixtures`. Fixtures are the emitters' real
  output, kept verbatim, never edited to pass.
- The contract holds `run:` as the parsed tree and judges only the standard's
  keys; the host's bundle format is the host's. Do not model it here.
- Errors are coded diagnostics (`coded-diagnostic`): a stable crate-prefixed
  code, args and an en-US Fluent message in `locales/en-US/messages.ftl`. No
  branching on message text.
- Read YAML through `angzarr-yaml` and JSON envelopes through
  `diagnostic-read`; do not add a parser.
- No OS-naming cfg, no `std::fs`/`std::env` outside the allowlist
  (`just lint-os`); the core crate does none of either.
- Cross-repo dependencies are git rev pins, never a `path`. To work against a
  local checkout use an uncommitted `[patch]` in `.cargo/config.toml`.
- Comments state what holds, not history. No provenance in code.

# The standard at a glance

| Rule | Where it is stated | Violation code (after `companion-contract-`) |
|---|---|---|
| Only the standard's keys (no description, notes, author, tags, distilled, installation) | `standard::*_KEYS`, `RETIRED_KEYS` | `violation-key-not-allowed` |
| Premise starts `You are about to` | `PREMISE_PREFIX` | `violation-premise-prefix` |
| Premise at most 200 characters, one sentence | `PREMISE_MAX_CHARS` | `violation-premise-too-long`, `violation-premise-not-one-sentence` |
| Fragment at most 3000 characters | `FRAGMENT_MAX_CHARS` | `violation-fragment-too-long` |
| Always-loaded text at most 400 characters | `ALWAYS_LOADED_MAX_CHARS` | `violation-always-loaded-too-long` |
| Skeleton title and sections | `SKELETON_SECTIONS` | `violation-skeleton-missing` |
| Hooks: `command` one word, `args` a list, `<tool> hook <purpose>` | `HOOK_SUBCOMMAND` | `violation-hook-command-is-one-string`, `-args-missing`, `-not-hook-subcommand`, `-wrong-program` |

Sizes count characters of the parsed text, not bytes or source lines.

# Gates

- `just lint` is clippy with warnings denied, plus the OS, fixture and
  architecture gates and the check that both `clippy.toml` files hold the
  canonical OS and filesystem rule. A failing gate is a finding: fix the
  cause, never bypass a hook or loosen a threshold.
- `just test` runs every crate; the contract's catalog test also holds each
  crate's `docs/diagnostics/<crate>.md` to its `messages.ftl`.
- A `Cargo.lock` change from a pin bump is its own commit, made after the
  other repository is pushed.
- Mutation testing is by hand (`just mutants-staged`), at the thresholds in the
  `justfile`; a survivor is a missing assertion, not a threshold to lower.

# Scope

This repository is the contract. It does not read a bundle's `run:` keys,
decide what a lock protocol means, or run a companion; ctxloom does. A
companion's loadout lives with the companion, not here.
