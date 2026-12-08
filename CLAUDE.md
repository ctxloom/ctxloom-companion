# Introduction

ctxloom-companion is the companion contract of the ctxloom family, defined
once, in one repository. A companion is a tool a host program runs to learn
what the tool contributes. The contract is two commands:

- `version --format json`: `{"name", "version", "lock_protocol"?}`.
- `loadout --format yaml`: one YAML document with a `run:` section (a bundle
  the host consumes every session) and an `init:` section (typed fields
  consumed once at setup).

ctxloom is the host; local-pins, taskloom and the test companion are tools.
This repository holds both sides' shared shape: the tool side prints it, the
host side reads it. What a host DOES with an answer (which `lock_protocol` is
too old, how a `run:` bundle is merged and judged) is the host's policy and
stays in the host.

# Tech stack

Rust; the toolchain is `rust-toolchain.toml`, the minimum is
`rust-version` in `Cargo.toml`, every dependency's version is `Cargo.lock`.
Family crates come by git rev: rust-support (`coded-diagnostic`,
`presentation`, `exit-code`) and angzarr (`angzarr-yaml`, the one YAML reader).
Tests run under cargo-nextest; mutation under cherenkov; hooks under lefthook.

# Layout: a crate's directory is its role

Every crate is at `crates/<ring>/<role>/<crate>`; `arch-rules.toml` is the
table of who may depend on whom (`just lint-arch`).

- `core/domain/companion-contract`: the wire types, pure. `Version` (the
  answer, borrowed where a tool writes it and owned where a host reads it;
  `from_json`, `new`, `write_text`), `Loadout` / `Init` / `Question`
  (`parse_loadout`), `UnknownKey`, `ContractError`. The loadout's `run:`
  section is the host's bundle format: held as `Value` (angzarr-yaml's tree)
  and checked to be a mapping, nothing more.
- `adapters/driving/companion`: the tool side. `Version` (a newtype over the
  contract's, rendered by presentation as json or bare text), `loadout()`
  (prints a tool's document verbatim, yaml only), `Asked`, `LoadoutError`.
  History of this crate comes from rust-support's
  `crates/adapters/driving/companion`.
- `tests/fixtures/` of the contract: what local-pins, taskloom and the stub
  companion print today, verbatim. They must keep reading.

# Commands

`just build`, `just test` (nextest), `just lint` (the OS, fixture and
architecture gates, the clippy-sync check, clippy with warnings denied),
`just lint-deps` (cargo-deny), `just fmt` / `just fmt-check`,
`just test-pkg <crate>` for the quick loop, `just regen-diagnostic-pages`
after a catalog change, `just hooks-install` once per clone. Every gate is
terse: a pass is one `ok` line; a failure is `FAIL <gate>` plus the extract,
the full log in `target/logs/<gate>.log` (`VERBOSE=1` shows all). Mutation is
by hand, before a batch reaches `main`: `just mutants-staged` (cherenkov and
GDB 14+), every tier at the justfile's `mutation_thresholds`.

# Coding rules

## Tests are in `*.test.rs` beside the code, written first

`foo.rs` ends with `#[cfg(test)] #[path = "foo.test.rs"] mod tests;`. Not
inline `mod tests { }`. Integration tests are `tests/*.rs`. Write the test,
watch it fail for the right reason, then implement. Name a test for the
behaviour: `test_<action>_<condition>_<result>`.

## The contract is defined here once

A change to a wire shape is a change to `companion-contract`, with a test that
reads the shapes already emitted. Do not copy a field list into a host or a
tool; depend on the contract. A shape that has been written to disk or printed
by a released tool keeps reading: add a reader for the old shape beside the new
one; never refuse it.

- The version answer: `version` must be a non-empty string; a missing `name`
  reads as empty; a missing `lock_protocol` reads as 0 and a 0 is not
  written; `lock_protocol` is 0 to `u32::MAX`; a field not named is ignored.
- The loadout is tolerant of keys and strict of structure: an unknown key is
  skipped and reported in `Loadout::unknown`, a value of the wrong shape or
  text that is no YAML is refused, and a document with neither section is
  refused as empty. A scalar is its text (no coercion: `5` is `"5"`, `yes` is
  `"yes"`); a null is empty.
- The key lists `TOP_KEYS`, `INIT_KEYS` and `QUESTION_KEYS` are the keys read;
  a test holds each to the parser.

## The core is pure

`core/*` does no I/O, reads no clock or environment (`crates/core/clippy.toml`
holds it, and repeats the root's rules: `just lint` checks they agree). It
depends on no adapter and on no program.

## Errors are localizable

Every error is a `coded_diagnostic::Diagnostic`: a stable code prefixed with
the crate's name, args, an en-US message in `locales/en-US/messages.ftl` using
exactly its args, a sample in `diagnostic_samples()`. Match on the enum or its
code, never on message text. `docs/diagnostics/<crate>.md` is generated
(`just regen-diagnostic-pages`); the crate's test fails when it is stale.

## OS and filesystem go through rust-support's seams

`clippy.toml` disallows the `std::fs`, `Path` and `std::env` calls that bypass
them; a test needing a file uses `include_str!` or rust-support's seams.
`just lint-os` keeps OS-specific code out (`scripts/os-cfg-allow.txt`). A
test's fake program is never a written executable (`just lint-fixtures`).

## Pins: by full commit, one of each

A dependency outside this repository from git is pinned by full commit in the
workspace `Cargo.toml`, never a branch, and all of one repository's crates at
one rev: rust-support at the rev angzarr holds, angzarr at the rev the family's
locks hold. Bump a pin on purpose, in its own commit, after the other
repository is pushed. To build against a local checkout, use a gitignored
`[patch]` in `.cargo/config.toml` (or `cargo local-pins`), and restore
`Cargo.lock` before committing.

## The gates are rust-support's kit, copied

`gates/` (`gates.just`, `lefthook.yml`, the OS, fixture and architecture
recipes, `clippy-disallowed.toml`) and `scripts/` are copies of rust-support's
at the pinned rev; the copies are independent. `just lint-arch` installs
`arch-lint` from that rev into `target/tools` on first use. A failing hook is
a finding: fix the cause and commit again; never `--no-verify`, never weaken a
gate to pass it.

## Mutation is a by-hand, required close-out step

Before a batch reaches `main`, `just mutants-staged` over the batch's diff
passes at the justfile's thresholds. A mutant judged equivalent gets
`#[cfg_attr(test, mutants::skip)]` with a one-line reason above it; never an
exclude or a lowered threshold.

## Comments say the invariant, not the history

No commit hashes, task ids or "added for X" in code or docs: git has them.
Comments say why, not what.
