# Wire shapes the emitters produce today

Each file is what a real emitter printed, kept verbatim so the contract keeps
reading it. The shared fixtures live here and nowhere else.

- `local-pins.loadout.yaml`: local-pins' `src/loadout.yaml`, what its
  `ctxloom-companion-local-pins loadout --format yaml` prints.
- `taskloom.loadout.yaml`: `taskloom loadout --format yaml`.
- `taskloom.version.json`, `local-pins.version.json`: `version --format json`
  as the family envelope (taskloom answers it as `manage version`).
- `taskloom.version.bare.json`, `ltk.version.bare.json`, `stub.version.json`:
  the old bare shape, which a reader still takes (an upcast).
- `stub.loadout.yaml`: what ctxloom's test companion answers: the loadout
  file beside it, verbatim.
- `conforming.loadout.yaml`: a loadout that meets the companion standard
  (`docs/companion-standard.md`) for the tool `demo`, run as `demo`.
- `violating/<rule>.loadout.yaml`: `conforming` with one flaw each, the one
  the conformance rule `<rule>` refuses; each is the rule's red fixture.
