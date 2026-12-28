# fedpaint r58 — machine glyph letter persistence

Base `merge/r56` 891b5a6 (r56+r57 merged: MachinesFooter
d15e545 via federation-r56 94e40c4, remote-row naming +
offline dim 9162891 via fedpaint-r57 1800cb2 — both verified
ancestors, not redone). Judge v1 `a29d4c6` read as text via
`gh api`: `packages/koko-client/src/machines.ts`
(`MachineSet.glyphs()`), `machineMerge.ts`
(`machineGlyphs`), `apps/gpuix/src/machines/index.ts`
(`machineRows`).

## Audit (candidates vs tree at 891b5a6)

- MachinesFooter: landed r56. Merged threads/projects
  painting + glyph badge + Activity chip + offline dim:
  landed r51/r52/r57.
- Glyph persistence: still owed (named in
  federation-r56/fedpaint-r57 docs and the `machine_badge`
  comment). `machine_badge` passed an empty assigned map
  on every paint and dropped `fresh`, so letters were
  recomputed over the current set each frame: renaming a
  machine, or adding one whose id sorts earlier with the
  same initial, reshuffled existing badges. **This lane.**
- Delegated remote children nesting (`merged.children`
  dropped in `apply_lists`), merged notes, remote thread
  open/routing, `ts_name` tooltip, second-machine
  verification: still owed, larger than one lane slice.

## Slice

- v1 rule (`MachineSet.glyphs()`): a machine keeps the
  letter it was first given (saved in its record,
  `record.glyph`), so renaming or adding a machine never
  reshuffles badges; a new machine takes the first free
  candidate of its name in id order; fresh letters are
  persisted at assignment time.
- `Rest::machine_glyphs` holds the assigned letters.
  Every `network.status` fold (answer or
  `network.changed` push) assigns fresh letters through
  the existing `merged::machine_glyphs` port and persists
  them; `machine_badge` now paints from the assigned map.
- Storage deviation, named: v1 saves into the client
  machine record (`machines.json`); members here are
  daemon-owned with no client record store, so letters
  persist to `machine-glyphs.json` in the app root beside
  `machine-updates.json` / `machine-names-hint.json`,
  loaded live only at startup (seeded scenes assign on
  the fly, paint unchanged). Missing/damaged file = none
  assigned; a failed write is silent and the next fresh
  letter retries, in-memory letters stand.
- Deviation, named: letters of machines absent from a
  status stay assigned (v1 frees a letter with the
  removed record). A transient omission must not free a
  letter and reshuffle the rest; a removed-then-readded
  machine keeps its old letter instead of taking a fresh
  candidate.

Seeded scenes carry no live status, so seeded paint is
unchanged by construction; no v1 ref frame for remote
rows, no Δ8 claimed. Not release-ready: unsigned, no
device test, no second machine.

Tests: `machine_glyph_letters_persist_across_renames`
(v1's satyamas/srv1544252 pair assigns S/Sr on first fold
and writes the file; renames keep S/Sr; a new
same-initial machine takes Si, not S; reload keeps every
letter; damaged file restores none).
