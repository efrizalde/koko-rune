# Pals receipts (r39 lane PALS RECEIPTS)

Base: `origin/main` aa1a9a0. v1 judge: koko `6b5042c`
v0.5.0. Recorded from v1: `pals/Receipts.tsx`,
`pals/PalsLayer.tsx` (`MemoryEntrySheet`),
`pals/SavedMemories.tsx` (`MemoryEntryEditor`
backLabel), `pals/store.ts`
(`openMemoryEntry`/`openPalSettings`),
`transcript/Turn.tsx` (placement),
`packages/koko-client/src/pals.ts`
(`isPalMemoryTool`/`palMemoryReceipts`/
`readMemoriesLabel`), `palLearning.ts`
(`palSkillReceipts`/`skillOfPath`/
`learnedSkillLabel`), `nativeToolResult.ts`
(`findToolJson`), and the v1 receipt tests in
`pals.test.ts` / `palLearning.test.ts`.

## Audit (before this lane)

- Pal chat (r38) painted no receipts: a settled Pal
  reply that saved/read memories or learned a skill
  showed only the generic "Worked for" fold.
- The receipt-opened entry was owed since r36
  (`docs/pals-memory-r36.md`): the entry editor
  existed inside Settings/drawer lists, but no sheet
  mounted it from a reply, and "Read N memories" had
  no route into Pal settings' Memory page.

## Landed

- Derivation (`src/pals_receipts.rs`, pure):
  `is_pal_memory_tool` (any harness spelling),
  `pal_memory_receipts` (write/consolidate ->
  "Remembered: <title>" once per entry in call order,
  re-save moves last and an updated entry stays
  updated; read/search/list collapse to distinct
  count + anonymous; failed/running/other tools count
  for nothing), `find_tool_json` (MCP content arrays,
  nested result, bare JSON text, depth/512KB caps),
  `pal_skill_receipts` (Write/Edit/MultiEdit/
  NotebookEdit/file_change/apply_patch writes under
  `<home>/skills/<folder>/`, created wins over later
  edits, dot-folders and `..` refused, Windows paths
  normalized). Input fallback when output is absent
  (name/title/scope from the call).
- Paint: pills under the settled answer, before
  Stopped/edited-files/footer (v1 `TurnFooterPre`
  order), only in a Pal thread and only once the turn
  ended; 24px, radius 999, gap 6 wrap, margin 6/4,
  brain/book/magic glyphs 12, label 11.5/500.
  Remembered pills press into the entry sheet (no
  scope = unpressable pill, like v1); skill pills are
  inert; "Read N memories" opens the Pal settings
  drawer on its Memory page (v1
  `openPalSettings(palId, 'memory')`).
- Receipt sheet: 520 right sheet over a scrim
  (press/Escape/Close back-label close), mounting the
  existing entry editor on a dedicated Receipt slot
  (`memory.read` on open, 800ms autosave + conflict
  card + delete confirm as in the lists; delete
  closes the sheet, v1 `onBack`). Scope retargets per
  receipt (user vs this Pal).
- Seeded scenes `pal-receipts`, `pal-receipts-dark`,
  `pal-receipt-entry` (+ CI snaps): two Remembered,
  one Learned skill, Read 3 memories; entry sheet
  open on the remembered entry.

## Still owed (exact)

- Omitted tool outputs: the transcript fold does not
  carry `outputOmitted`, so v1's `hydrateToolOutput`
  re-read (`threads.tool_output`) has no trigger;
  receipts use the input fallback and a read count
  can undercount when its output was left out of the
  page. General transcript infra, not receipts-only.
- Desk strip + Pal turn cards + calm/technical
  transcript switching (r38 owed, separate lanes);
  receipts paint in both modes like v1.
- Parity % vs 6b5042c refs: no Pals receipts
  reference frame captured; seeded scenes eye-checked
  only, no number claimed. Not release-ready:
  unsigned, no device test.

## Gate

fmt clean; clippy `--workspace --all-targets
-D warnings` clean local + CI; targeted unit tests
16 pass (`pals_receipts` 6 incl. v1 pals/palLearning
cases, `pals_memory` 10 incl. receipt sheet
open/delete); CI linux green 51921858814 (full test
suite + snaps), seeded `pal-receipts{,-dark}` +
`pal-receipt-entry` snaps eye-checked (pills under
the answer, 520 sheet with Close/Delete/Title/
Memory). ohmyrust audit: 0 errors in this lane's
files (2 warnings: new module 983 lines incl. tests,
clone density; repo-wide pre-existing 1 error/84
warnings unchanged in kind).
