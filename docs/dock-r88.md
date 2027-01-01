# Round 88 dock: Kept drafts survive a crash, "Restored draft" header

Lane `feat/r88-dock`, base `11caac8`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r87.md`
owed list ("Header 'Restored draft' label and the
kept-draft store behind it"), v1 source at `4dcaca7`
read as text via gh api
(`apps/gpuix/src/dock/fileBuffers.ts` kept copies,
`apps/gpuix/src/dock/Explorer.tsx` header label).

## Gap

v1 keeps a local copy of every dirty file buffer
(`koko.fileDrafts`: buffer key to unsaved text, base
disk version, write time; at most 20 copies / 8 MiB,
30-day prune, 300ms write debounce), so a crash or
kill does not lose unsaved edits. On the next open
the copy comes back: identical text restores nothing,
the same disk version restores as unsaved with the
header reading "Restored draft" (not "Unsaved"), and
a moved-on disk raises the conflict bar. The port
held dirty buffers in memory only (`buffer`/`stash`),
so a crash lost them and the header could never read
"Restored draft".

## Landed

- `src/dock.rs`: `FileBuffer.restored` (v1 `restored`),
  cleared when a save settles clean, on Reload, and
  when a clean buffer follows the disk; typed-during-
  save keeps it. Header paints Saving… / Restored
  draft / Unsaved in v1's order.
- `src/dock.rs`: kept-draft store in `file-drafts.json`
  beside the other app-root prefs (the port's
  diff-comments precedent for v1's UI-store record),
  same record shape and `p:<project>\0<path>` key,
  same caps (20 copies, 8 MiB of UTF-16 units, newest
  always survives), 30-day prune on first read,
  off-shape entries dropped. Loaded live only
  (`cfg(not(test))` in `set_context`, note-tabs
  precedent); seeded/test docks never persist.
- `src/dock.rs`: the tick folds the current project's
  dirty buffers (open + stashed) into the store with
  v1's 300ms debounce; other projects' copies stand.
  A change that only drops copies (saved, typed back
  to base) writes at once; discard, Reload, Overwrite
  (`keepMine`), and a context switch flush
  immediately, so a crash right after cannot resurrect
  discarded edits or lose the outgoing project's.
  Conflicted buffers keep the base version their edits
  were based on (restored conflicts keep the stored
  base), as v1 `keepDraft`.
- `src/dock.rs`: `buffer_from_read` (v1 `openBuffer`)
  restores on a fresh buffer from a landed read and
  on the file-tab reopen rebuild; identical text
  clears the copy, same version restores unsaved,
  moved-on disk restores into the conflict.
- Test: `kept_draft_survives_restart_and_restores`
  (debounce, stored record, restart restore, save
  clears, moved-on conflict + Reload clears, identical
  clears, prune/cap bounds).

Named deviations: the port's editor reads project
files only, so keys are always the `p:` leg (v1 also
has thread-workspace `t:` buffers); an empty record
drops the file instead of storing `{}`.

Seeded scenes hold no buffer and load no store, so no
parity number vs `4dcaca7` is claimed from this lane.

## Owed still (named, not started)

- Tooltip align-start (v1 `Tip align="start"`): Rune
  `help` exposes side only at the pinned rev.
- Send-to row with its sendTo icon (needs the
  machines list and `files.send` in the dock; v1
  renders nothing with a single machine), and the
  remote-file download before open/reveal/copy with
  the remote menus.
- A real multi-language syntax document (v1 parses
  per language on a worker; the port's `highlight` is
  the Rust-shaped tiny tint).
- Remote-machine guard on the open-in chord/menu
  group (the port's dock reads the local project, so
  no remote absolute path reaches it yet).
- The PDF preview itself.
- Editor gutter numbers over wrapped rows.
- Tab menu Duplicate/Mute (browser documents) and
  Open in main (main-area document tabs), dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, group label in the
  files header (needs the group/member total the
  dock lacks; changed repos alone would misstate
  "2 of 3 repos" as "2 repos").

Gate: `cargo fmt` clean on the touched file; targeted
test result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here. Not
release-ready: unsigned, no device test.
