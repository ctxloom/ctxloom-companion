# ctxloom-companion's task runner. The git-hook gates and their recipes (fmt,
# fmt-check, fmt-staged, test, test-staged, mutants-staged, lint-deps,
# secrets-scan-staged and the `_run` machinery) are gates/gates.just, imported
# below; this file gives them this repository's parameters and keeps its own
# recipes (`build`, `lint`, `test-pkg`). The OS, fixture and architecture
# gates are rust-support's templates (gates/os-gates.just,
# gates/fixture-gates.just, gates/arch-gates.just), copied. Prerequisites:
# rustup (the pinned toolchain), just, cargo-nextest, cargo-deny, gitleaks,
# lefthook, jq, and, for mutation runs only, cherenkov with GDB 14+.

TOP := `git rev-parse --show-toplevel`

import 'gates/gates.just'
import 'gates/os-gates.just'
import 'gates/fixture-gates.just'
import 'gates/arch-gates.just'

# What gates/os-gates.just takes from this justfile: the pure crates compile
# for Windows unchanged.
windows_packages := "--workspace"
clippy_template := TOP / "gates/clippy-disallowed.toml"

# The staged tree is a sibling of the checkout, not under target/: cargo reads
# .cargo/config.toml from every parent directory, so under the checkout it
# would pick up a local-pins override and gate sibling checkouts instead of
# the commit's pinned dependencies.
staged_tree := "../.{name}.staged"

# No feature is turned on by what a commit changes.
feature_rules := ""
features_prepare := ""

# Mutation kill-rate thresholds, percent, by crate path: the one place they
# are stated. A mutant is judged by the longest prefix its file matches; one
# matching none fails the gate, so a new tier gets a threshold before it gets
# code. The contract's types are pure validation and the tool side is
# adapter glue over them.
mutation_thresholds := "crates/core=90 crates/adapters=90"

# Staged paths outside any crate that can change what every crate builds or
# tests: one of these staged tests the whole workspace.
workspace_wide := "Cargo.toml Cargo.lock rust-toolchain.toml clippy.toml .cargo/config.toml .cargo/config"

# rust-support's pinned commit, the rev the crates are pinned at: the
# architecture lint and the diagnostics page writer are built from it into
# target/tools on first use.
rust_support_rev := "93c5ca7324b2c4c9ff153c6590b2235bf6e04b5d"
arch_lint := TOP / "target/tools/bin/arch-lint"

[no-exit-message]
_arch-lint-ready:
    #!/usr/bin/env bash
    set -euo pipefail
    [ -x '{{arch_lint}}' ] && exit 0
    cargo install --git https://github.com/benjaminabbitt/rust-support --rev {{rust_support_rev}} \
        arch-lint --locked --root '{{TOP}}/target/tools' --quiet

# Build every crate.
[no-exit-message]
build:
    #!/usr/bin/env bash
    set -euo pipefail
    terse=(-q --message-format=short)
    [ "${VERBOSE:-}" = 1 ] && terse=()
    exec just --justfile {{TOP}}/justfile _run build workspace cargo \
        cargo build "${terse[@]}" --manifest-path {{TOP}}/Cargo.toml --workspace

# Clippy, warnings denied, after the OS, fixture and architecture gates and the
# check that both clippy.toml files hold the canonical OS and filesystem rule
# with one nesting threshold (clippy reads only the nearest clippy.toml).
[no-exit-message]
lint: lint-os lint-fixtures lint-arch lint-clippy-sync
    #!/usr/bin/env bash
    set -euo pipefail
    {{TOP}}/scripts/clippy-sync-check.sh {{TOP}}/crates/core/clippy.toml {{clippy_template}}
    root=$(grep '^excessive-nesting-threshold' {{TOP}}/clippy.toml)
    core=$(grep '^excessive-nesting-threshold' {{TOP}}/crates/core/clippy.toml)
    if [ "$root" != "$core" ]; then
        echo "FAIL lint: clippy.toml ($root) and crates/core/clippy.toml ($core) disagree on nesting" >&2
        exit 1
    fi
    terse=(-q --message-format=short)
    [ "${VERBOSE:-}" = 1 ] && terse=()
    exec just --justfile {{TOP}}/justfile _run lint workspace cargo \
        cargo clippy "${terse[@]}" --manifest-path {{TOP}}/Cargo.toml --workspace --all-targets -- -D warnings

# Write each crate's diagnostics page, docs/diagnostics/<crate>.md, from its
# catalog: what each crate's staleness test holds the page to.
[no-exit-message]
regen-diagnostic-pages:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p {{TOP}}/docs/diagnostics
    # The page writer is an example of coded-diagnostic, a git dependency:
    # installed from the pinned rev into target/tools.
    cargo install --git https://github.com/benjaminabbitt/rust-support --rev {{rust_support_rev}} \
        coded-diagnostic --example page --locked --root '{{TOP}}/target/tools' --quiet
    page='{{TOP}}/target/tools/bin/page'
    for ftl in {{TOP}}/crates/*/*/*/locales/en-US/messages.ftl; do
        krate="$(basename "$(dirname "$(dirname "$(dirname "$ftl")")")")"
        { echo "$krate"; cat "$ftl"; } | "$page" > "{{TOP}}/docs/diagnostics/$krate.md"
        echo "wrote docs/diagnostics/$krate.md"
    done

hooks-install:
    lefthook install

# The tests of the named crates only (the gates' `_tests`): the quick loop.
[no-exit-message]
test-pkg +packages: (_require-nextest "test-pkg")
    @just --justfile '{{TOP}}/justfile' _run test-pkg "{{packages}}" tests just --justfile '{{TOP}}/justfile' _tests {{packages}}

# Hold a tool's loadout to the companion standard (docs/companion-standard.md),
# read-only: `just conform <tool> <program>` with the loadout on stdin, e.g.
# `taskloom loadout --format yaml | just conform taskloom taskloom`.
[no-exit-message]
conform tool program:
    @cargo run -q --manifest-path {{TOP}}/Cargo.toml -p companion-conform -- {{tool}} {{program}}
