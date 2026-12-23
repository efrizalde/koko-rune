# v1 delta audit: 141fec4 (0.4.2) -> 49fe014 (0.4.3)

Audit 2026-12-24. Pin target
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (2026-12-23T17:09:43Z,
merge PR #1673, release bump 0.4.3; verified still koko main
at audit time). Compare `141fec4...49fe014` via GitHub API:
21 commits (incl. 8 merges), 64 files — 16 `apps/gpuix`,
12 `apps/mobile`, 16 `crates/koko-daemon`, 6
`crates/koko-protocol`, 5 `crates/koko-store`, 5
`packages/koko-client`, 1 `crates/koko-drivers`, root
CHANGELOG/Cargo rest. Unlike the 141fec4 chase this delta
**does** touch the wire, additively only: protocol gains
`result_unknown` (tool-result event + transcript entry,
`serde(default, skip_serializing_if = not)`) and
`ScheduleDetail.older_runs_exist` (`serde(default)`), schema
snapshots updated. Old payloads decode unchanged; seed
shapes stay valid (absent = false), only seed version
strings move 0.4.2 -> 0.4.3. Bundled kokod moves pin with
the refs (`docs/refs-49fe014.md`), so the daemon half of
result-unknown and the schedules flag arrive via the pin;
the desktop rendering is owed below. FORK commit unchanged
`a84c94ae` (verified both revs).

Status key as before: **owed** = desktop-visible and
missing/partial in koko-rune, **snap-possible** = may move a
seeded frame (re-measure decides, never assumed), **n/a** =
no corresponding surface/mechanism today or substrate-only.
Sibling lanes `feat/delta-49f-changes` and
`feat/delta-49f-rest` are porting the desktop items
concurrently; this audit records, it does not duplicate.

## Desktop (`apps/gpuix`, 16 files)

- **fd14728+362beb9 changes: select several files for one
  stage/unstage/discard — owed, snap-possible (dock
  changes).** `dock/Diff.tsx` + `environment/commitActions.ts`:
  Cmd/Ctrl-click toggles, Shift-click/Shift+Space/Shift+arrows
  take a range, plain click keeps a one-file anchor and still
  opens; selection bar (`N selected`, Stage/Unstage/Discard
  naming subset counts for mixed staged/unstaged, batch
  discard warning, Clear, blocker line), selected row paints
  `primary.bg`, tooltip names the gestures. Batch verbs call
  the same `git.stage|unstage|discard` with many paths — no
  new RPC. Seeded changes frame is at rest (no selection),
  so likely snap-neutral; capture decides.
- **e98b792 changes find: count matches in visible files
  only — owed.** `dock/diffPatch.ts` `findInVisiblePatches`:
  loaded patches outlive a path-filter change, so the count
  (and the "in first N files" cap note) now reads visible
  files only. Interaction-only; seeded frames snap-neutral.
- **e02b0ad+2156f0e transcript: result-unknown rows muted,
  not failed red, mark kept on narrow rows — owed,
  snap-possible (transcript).** `transcript/rows.tsx` +
  `WorkRun.tsx` read the new `result_unknown` flag: row
  labelled result unknown in muted ink instead of the failed
  treatment. Seeded transcript carries no result-unknown
  entry, so likely snap-neutral; capture decides.
- **fa2733d terminal: mark finished commands with exit
  status — owed, snap-possible (terminal).**
  `terminal/vt.ts` + `Terminal.tsx` + `screenReader.ts`:
  finished command blocks carry their exit mark. Seeded
  terminal frame may or may not show a finished command;
  capture decides.
- **945bf8c schedules: say when older past runs are hidden
  — owed.** `schedules/ScheduleEditor.tsx` + `store.ts` read
  `older_runs_exist` from `schedules.get` and note under Past
  runs that older runs are hidden. Editor-only surface;
  seeded schedules frame snap-neutral.
- **02b30e8 release bump 0.4.3 — snap-possible (any
  version-painting surface).** Workspace version, CHANGELOG,
  `platform/releaseHistory.json` (+124 lines: 0.4.3 entry).
  About/WhatsNew surfaces may paint the new entry; seeded
  scenes don't open them, capture decides.

## Daemon / protocol / store (arrives via bundled pin)

- **ec7d774 daemon: mark tools whose agent exits before
  returning as result unknown.** Orchestrator/open-work/
  projection mark the completion + transcript entry
  `result_unknown` (agent exit, daemon stop/restart, turn
  end); a real result recorded later replaces the mark.
  This is the producer half — bundled kokod at 49fe014
  emits it; koko-rune must not render it as failed (desktop
  item above) and must tolerate the field on decode.
- **945bf8c daemon half: `older_runs_exist`** set when the
  past-runs list is cut at the limit. Arrives via pin.
- Drivers `sessions/mod.rs` one-line touch rides the same
  marking; no new RPC method, event kind, or store schema
  version — additive fields only.

## Mobile (`apps/mobile`, 12 files) — not ported

- **dc6e217 long-press a pull request card to copy its
  link** (PR #1629), **fc0363e schedules hidden-runs note
  alignment/reload-failure clear**, mobile result-unknown
  row treatment (`WorkRow.tsx`, `turnRows.ts`), 0.4.3
  version strings. Mobile-only; named here, not ported
  (desktop-first, mobile later per roadmap).

## Owed after this chase

Desktop delta port (sibling lanes above). Refs re-capture
at 49fe014 + parity re-measure done 2026-12-24
(`docs/refs-49fe014.md`: 18-surface mean 94.66 vs
49fe014; 47/48 frames byte-identical to 141fec4, so the
desktop delta is unmeasured by the seeded frames). Delete
`reference-141fec4/` dirs in a separate commit once the
new gate is accepted.
