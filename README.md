# ctxloom-companion

The companion contract of the ctxloom family: what a companion tool answers
to `version --format json` and `loadout --format yaml`, and what the host
(ctxloom) reads, defined once.

| Crate | Role | What it is |
|---|---|---|
| `companion-contract` | `core/domain` | The wire types the host parses: `Version` (the family envelope, the bare form still read), `Loadout` and `parse_loadout`, the standard's constants (`standard`) and `check_conformance`. Pure. |
| `companion` | `adapters/driving` | The tool side: `write_version`, `loadout`, `Asked`, the refusals. |
| `companion-conform` | `root/bin` | `<tool> loadout --format yaml \| companion-conform <tool> <program>`. |

The standard every companion follows is `docs/companion-standard.md`.

What a host does with an answer (which lock protocol is too old, how a
loadout's `run:` bundle is merged) is the host's policy and stays in the host.

## Commands

`just build`, `just lint`, `just test`, `just fmt`, `just lint-deps`; the
others are in `CLAUDE.md`. The gate kit is rust-support's (`gates/`).

## Licence

Apache-2.0 OR BSD-3-Clause.
