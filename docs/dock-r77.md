# Round 77 dock: header Save button removed, Preview gated

Lane `feat/r77-dock`, base `21914ef`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r76.md`
owed list ("The header Save button the port paints
while dirty has no v1 counterpart"), v1 source at
`4dcaca7` read as text via gh api
(`apps/gpuix/src/dock/Explorer.tsx` FileViewer header,
lines 623-630, and `canPreview`/`showPreview`).
No parity number vs `4dcaca7` claimed; the header
Save button painted only live while dirty and the
preview toggle only live, so seeded frames are
unchanged by construction.

## Gap

The editor header painted a secondary Save button
while the buffer was dirty. v1's header is breadcrumb,
encoding, Saving/Unsaved, the Preview toggle, and the
file-actions ellipsis — Save lives in that menu
(r75) and on the save chord only. Beside it, the
Preview toggle painted for any previewable path as
soon as the tab opened: v1 `canPreview` requires a
landed read that is neither binary nor truncated,
and a truncated previewable file paints its code,
where the port previewed the partial read (markdown
and table/html/svg/rtf arms alike).

## Landed

- `src/dock.rs`: header Save button (`dock-file-save`)
  deleted; saving stays on the file-actions menu row,
  the save chord, autosave, and the close/gone/
  convert bars, all unchanged.
- `can_preview(kind, file)` (v1 `canPreview`): the
  toggle paints only for a preview kind with a
  landed, non-binary, non-truncated read; its key is
  v1's `file-preview-toggle`. Label still reads the
  shown state (Preview / Source / Raw for tables).
- Both preview arms (markdown, other kinds) also
  require `!truncated`, so a capped read falls
  through to the read-only code rows as in v1
  instead of previewing a partial file.
- Test: `can_preview` truth table (whole, no kind,
  no read, truncated, binary) beside the r75/r76
  menu enablement test.

## Owed still (named, not started)

- Reopen as encoding submenu (the rest of v1's top
  menu group; no reopen-as read in the port yet); PDF
  Reload row and PDF folder-only breadcrumb (no PDF
  preview in the port); Open-in editor list; Reveal
  folder icon with a menu-icon pass; Send-to row;
  v1's auto-open of other binary/video files;
  remote-file download before open/reveal/copy with
  the remote menus.
- Header "Restored draft" label (v1 `buffer.restored`)
  has no port buffer state yet; Unsaved paints for a
  restored draft too.
- Editor gutter numbers do not yet track wrapped rows
  in the editable field (fixed 20px rows; v1's native
  gutter keeps each number on its line).
- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`), tab menu Duplicate/Mute and Open
  in main, dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line, group label in the files header (r72-r76
  lists, otherwise unchanged).

Gate: `rustfmt` on the touched file; targeted check
result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
