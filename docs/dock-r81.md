# Round 81 dock: ⌘⇧O open-in chord

Lane `feat/r81-dock`, base `2b9ea82`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r80.md`
owed list ("⌘⇧O chord itself (the shortcut label
paints; the key handler is a shell/keybinding seam,
not dock paint)"), v1 source at `4dcaca7` read as
text via gh api (`apps/gpuix/src/dock/Explorer.tsx`
FileViewer keys + `openIn`, `apps/gpuix/src/dock/
editors.ts` `defaultEditor`/`openInEditor`). No
parity number vs `4dcaca7` claimed; the chord paints
nothing, so seeded frames are unchanged by
construction.

## Gap

r80 painted the "Open in" menu group with ⌘⇧O on
the preferred editor, but pressing the chord did
nothing. v1's FileViewer key handler opens the file
in the default editor (saved pick, else first
installed) at the caret line, PDFs included, and
consumes the chord even when no editor or absolute
path resolves.

## Landed

- `src/dock.rs`: `open_in_chord` beside `save_chord`
  (command + Shift, no Alt; Ctrl+Shift+O off macOS
  via `is_command`, matching the ⌘S/⌘⇧L arms), wired
  into the editor pane's existing `on_key_preview`
  next to Save/Find/Go-to-line. It resolves the
  absolute path from the local project and the
  preferred editor (`default_editor` over the saved
  `koko.files.editor` pick), live only like the menu
  group since detection probes this machine; no
  editor or no absolute path is a quiet no-op and
  the chord is still consumed, as in v1. No PDF gate:
  v1's handler is not PDF-gated either, so a PDF tab
  opens at line 1 (no buffer, no caret).
- The menu row's press body is now the shared
  `open_dock_file_in` (caret line at press time,
  pick saved as default, failure in the notice pill),
  so menu and chord cannot drift; the r80 row calls
  it unchanged.
- Test: `editor_save_and_open_in_chords_and_gone_
  reason` gains the chord shape (Shift required, Alt
  and typed `O` rejected).

## Owed still (named, not started)

- Linux login-shell PATH refresh for editor
  detection (v1 re-detects once the login shell
  answers; the port probes PATH + `~/.local/bin` +
  `/snap/bin` once). The chord and menu group also
  have no remote-machine guard yet: the port dock
  reads the local project, so no absolute path means
  no open.
- PDF Reload row and PDF folder-only breadcrumb (no
  PDF preview in the port); Reveal folder icon with
  a menu-icon pass; Send-to row; remote-file
  download before open/reveal/copy with the remote
  menus.
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Archive entry visual hover tooltip, tab menu
  Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode yet), group label in
  the files header (r72-r80 lists, otherwise
  unchanged).

Gate: `rustfmt` on the touched file; targeted check
result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
