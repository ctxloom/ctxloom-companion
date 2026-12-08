# Wire shapes the emitters produce today

Each file is what a real emitter printed, kept verbatim so the contract keeps
reading it:

- `local-pins.loadout.yaml`: local-pins' `src/loadout.yaml`, what its
  `ctxloom-companion-local-pins loadout --format yaml` prints.
- `taskloom.loadout.yaml`: `taskloom loadout --format yaml`.
- `taskloom.version.json`: the `value` of `taskloom manage version --format
  json`'s envelope (the answer, without the envelope).
- `stub.version.json`, `stub.loadout.yaml`: what ctxloom's test companion
  (`ctxloom-companion-stub`) answers, from its source: a name and a version
  with no `lock_protocol`, and the loadout file beside it verbatim.
