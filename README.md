# ctxloom-companion

The companion contract of the ctxloom family: what a host program reads from a
tool it runs to learn what the tool contributes.

| Command | Answer |
|---|---|
| `<tool> version --format json` | `{"name": "...", "version": "...", "lock_protocol": 2}` (`lock_protocol` left out when 0) |
| `<tool> loadout --format yaml` | one YAML document: `run:` (a bundle consumed every session) and `init:` (`setup_guidance`, `tooling`, `legacy_context`, `questions`, consumed once at setup) |

## Crates

- `companion-contract` (`crates/core/domain`): the wire types and their
  (de)serialization and validation, for the host to read and the tool to write:
  `Version`, `Loadout`, `parse_loadout`, `ContractError`.
- `companion` (`crates/adapters/driving`): the tool side: render a `Version` as
  json or text, print a loadout document as yaml.

```rust
// A host reading a tool's answers:
let answer = companion_contract::Version::from_json(&stdout)?;
let loadout = companion_contract::parse_loadout(&stdout)?;

// A tool answering:
companion::loadout(asked, include_str!("loadout.yaml"), &mut std::io::stdout())?;
presentation::render(&mut std::io::stdout(), format, &companion::Version::new("tool", "1.0.0", 2))?;
```

## Development

`just build`, `just lint`, `just test`; see `CLAUDE.md`. License: Apache-2.0 OR
BSD-3-Clause.
