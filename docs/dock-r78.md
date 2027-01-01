# Round 78 dock: binary/video files auto-open outside

Lane `feat/r78-dock`, base `86aba80`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r77.md`
owed list ("v1's auto-open of other binary/video
files"), v1 source at `4dcaca7` read as text via gh
api (`apps/gpuix/src/dock/Explorer.tsx` FileViewer
auto-open effect, `apps/gpuix/src/dock/previewFiles.ts`
`opensOutsideOnOpen`). No parity number vs `4dcaca7`
claimed; the open fires only on a live landed read,
so seeded frames are unchanged by construction.

## Gap

Opening a binary or video file in a dock file tab
only painted the binary note. v1's FileViewer effect
opens it in the default app on its own when a thread
is open, the file is not a PDF, it is not a held
archive/office document, and the read is binary or
the path ends `.mp4/.mov/.mkv/.webm/.avi`. Held
archives/office documents keep the deliberate "Open
outside Koko" click.

## Landed

- `src/dock.rs`: `auto_open_outside(path, binary,
  thread_open)` is v1's effect predicate (PDF and
  held-extension exclusions included). A landed
  `files.read` that matches queues one outside open
  (`outside_open_pending`, drained by
  `take_outside_open`); a (thread, path) guard keeps
  the 2s disk poll from reopening the outside app,
  and a read that stops auto-opening re-arms it like
  v1's `file.binary` effect dependency. Switching
  files or threads clears both.
- `src/main.rs` (shared, minimal): the Dock event
  arm drains the queue through the existing
  `open_dock_file` (now `pub(crate)`), so success is
  silent and failure lands in the notice pill, same
  as the menu Open row. Remote-file download before
  open stays owed with the remote menus, as before.
- Test: `binary_and_video_files_auto_open_outside_once`
  (predicate truth table plus queue-once/re-arm
  through `apply`).

## Owed still (named, not started)

- Reopen as encoding submenu (the rest of v1's top
  menu group; no reopen-as read in the port yet); PDF
  Reload row and PDF folder-only breadcrumb (no PDF
  preview in the port); Open-in editor list; Reveal
  folder icon with a menu-icon pass; Send-to row;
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
  line, group label in the files header (r72-r77
  lists, otherwise unchanged).

Gate: `rustfmt` on the touched files; targeted check
result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
