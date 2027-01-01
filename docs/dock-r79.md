# Round 79 dock: Reopen as encoding submenu

Lane `feat/r79-dock`, base `ffd21ee`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r78.md`
owed list ("Reopen as encoding submenu (the rest of
v1's top menu group; no reopen-as read in the port
yet)"), v1 source at `4dcaca7` read as text via gh
api (`apps/gpuix/src/dock/Explorer.tsx` FileViewer
menu + `reopenAs`, `apps/gpuix/src/dock/fileBuffers.ts`
`readFile`). No parity number vs `4dcaca7` claimed;
the submenu paints only in the live file-actions menu
on a landed text read, so seeded frames are unchanged
by construction.

## Gap

A mis-detected legacy file could not be re-read in
another encoding: the file-actions menu's top group
ended at Wrap lines. v1 paints a "Reopen as" submenu
(UTF-8, GBK, Shift_JIS, CP949, Windows-1252) whenever
a text read has landed, rows disabled while the
buffer is dirty or saving, and picking one re-reads
with `files.read`'s `encoding` param so edits are
never reinterpreted.

## Landed

- `src/dock.rs`: "Reopen as" row after Wrap lines,
  only on a landed non-binary read and never for PDFs
  (v1's `file && !file.binary` inside the non-PDF
  group); it expands the five encoding rows in flow
  under itself, keeping the menu open like v1's hover
  submenu (the port menu paints in flow; v1's 180-wide
  flyout has no substrate here). Rows carry v1's
  `file-encoding-<encoding>` keys and disable while
  dirty or saving (`reopen_as_enabled`). The expansion
  resets when the menu toggles/closes or the file
  switches. `reopen_as` guards a dirty buffer again
  (v1 `reopenAs`) and queues the re-read; the landed
  read folds through `adopt_read`, so text and the
  header encoding adopt together.
- `src/dock_rpc.rs` / `src/daemon.rs` (shared,
  minimal): `DockFetch::File` gains `encoding`, sent
  as the `files.read` `encoding` param only when
  chosen (v1 `undefined` omits it); ordinary reads
  pass `None` and are byte-identical on the wire.
- Tests: `reopen_as_rereads_with_encoding_only_when_clean`
  (queue shape, landed adopt of text+encoding, dirty
  no-op), enablement/order assertions beside the
  r75-r77 menu test, and the daemon fake now asserts
  the `encoding` param on `files.read`.

## Owed still (named, not started)

- PDF Reload row and PDF folder-only breadcrumb (no
  PDF preview in the port); Open-in editor list;
  Reveal folder icon with a menu-icon pass; Send-to
  row; remote-file download before open/reveal/copy
  with the remote menus.
- Header "Restored draft" label (v1 `buffer.restored`)
  has no port buffer state yet; Unsaved paints for a
  restored draft too. The kept-draft store behind it
  (v1 `koko.fileDrafts`: bounded, 30-day prune,
  conflict on moved disk version) is the real unit.
- Editor gutter numbers do not yet track wrapped rows
  in the editable field (fixed 20px rows; v1's native
  gutter keeps each number on its line).
- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`), tab menu Duplicate/Mute and Open
  in main, dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line, group label in the files header (r72-r78
  lists, otherwise unchanged).

Gate: `rustfmt` on the touched files; targeted check
result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
