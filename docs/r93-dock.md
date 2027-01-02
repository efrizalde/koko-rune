# r93 dock — a deleted file is never saved over the checkout

Gap: when the open file was deleted on disk under
unsaved edits (a checkout move), the port's gone bar
offered "Save to recreate it" and `save_file` wrote it
back with no expected version — silently undoing the
checkout. A clean gone buffer also painted a bar v1
never shows.

v1 evidence (pin `4dcaca7`, read via
`gh api repos/efrizalde/koko`):

- `apps/gpuix/src/dock/fileBuffers.ts` — `noteGone`:
  "keep any edits and mark the buffer gone, so autosave
  and save stay off until it returns or the edits are
  discarded"; gone clears any conflict. `saveBuffer` /
  `writeBuffer` return false while `buffer.gone`.
- `apps/gpuix/src/dock/Explorer.tsx` — the bar paints
  only for `buffer.conflict || (buffer.gone &&
  buffer.dirty)`: "`<name>` was deleted on disk. Your
  edits are kept here and are not saved over the
  checkout." with Copy contents and Reload; Reload asks
  ("Reloading discards your edits.", Keep editing /
  Discard edits), and Discard drops the buffer, forgets
  the read, and re-reads the path, tab kept.

Port (`src/dock.rs` only): `save_file` no-ops while
`file_gone` (autosave already gated, ⌘S and the
close-dirty Save now agree), the poll's gone verdict
clears a standing conflict, and the gone bar matches
v1's copy and buttons — Copy contents copies the kept
edits, Reload reuses `confirm_reload`, and
`discard_gone_file` drops buffer + stash + kept draft
and force-re-reads, so a still-missing file lands as
the open error and a returned one opens fresh. A clean
gone buffer paints no bar.

Test: `editor_disk_poll_gone_bar_never_saves_over_checkout`
(formerly asserted the recreate) covers the poll gone
verdict keeping edits, save queueing nothing while
gone, discard re-reading into the open error with the
tab kept, and the file returning clean.

Seeded scenes hold no live buffer, so no parity number
vs `4dcaca7` is claimed from this lane. Not
release-ready: unsigned, no device test.
