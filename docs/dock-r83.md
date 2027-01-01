# Round 83 dock: PDF Reload row and folder-only breadcrumb

Lane `feat/r83-dock`, base `e45db3e`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r82.md`
owed list ("PDF Reload row and PDF folder-only
breadcrumb (no PDF preview in the port)"), v1 source at
`4dcaca7` read as text via gh api
(`apps/gpuix/src/dock/Explorer.tsx` FileViewer: the
header label and the file-actions menu).

## Gap

For a PDF tab v1's header keeps only the folder
(`path.split('/').slice(0, -1).join(' › ')`, because
the tab already shows the file name) and its
file-actions menu starts with Reload
(`file-action-reload-pdf`, always enabled), then a
separator, then Open/Reveal. The port painted the
full path breadcrumb for PDFs too, and its menu
painted only the separator where Reload belongs — a
PDF changed on disk had no way to re-read it from the
menu.

## Landed

- `src/dock.rs`: `editor_breadcrumb` is v1's header
  label (full ` › ` path, folder only for PDFs, empty
  for a root PDF); the editor header paints it.
- `src/dock.rs`: the PDF menu paints the Reload row
  (`file-action-reload-pdf`) before the separator, in
  v1's order; pressing it runs `reload_pdf`, a forced
  re-read of the open file through the existing
  `queue_file(Refresh::Force)` fetch (the port has no
  PDF preview to refetch, so the read itself is what
  reloads: size, binary note, and gone state follow
  the disk). Seeded and non-PDF presses are no-ops.
- Tests: `editor_breadcrumb_keeps_only_the_folder_for_pdfs`
  and `reload_pdf_rereads_only_a_live_pdf`.

Seeded scenes paint no PDF tab and keep the menu
closed, so no parity number vs `4dcaca7` is claimed
from this lane.

## Owed still (named, not started)

- A real multi-language syntax document (v1 parses
  per language on a worker; the port's `highlight` is
  the Rust-shaped tiny tint the seeded/read-only rows
  already use, so live and read-only now agree with
  each other, not yet with v1 on non-Rust files).
- Linux login-shell PATH refresh for editor
  detection; remote-machine guard on the open-in
  chord/menu group.
- The PDF preview itself; Reveal folder icon with a
  menu-icon pass; Send-to row; remote-file download
  before open/reveal/copy with the remote menus.
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Archive entry visual hover tooltip, tab menu
  Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode yet), group label in
  the files header (r72-r82 lists, otherwise
  unchanged).

Gate: `cargo fmt` clean on the touched file; targeted
check/test result in the lane report. CI on push is
the full compile/clippy/test gate; no CI-green claim
here. Not release-ready: unsigned, no device test.
