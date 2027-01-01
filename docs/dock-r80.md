# Round 80 dock: Open-in editor list

Lane `feat/r80-dock`, base `16f9f75`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r79.md`
owed list ("Open-in editor list"), v1 source at
`4dcaca7` read as text via gh api
(`apps/gpuix/src/dock/Explorer.tsx` FileViewer menu +
`openIn`, `apps/gpuix/src/dock/editors.ts`
`installedEditors`/`defaultEditor`/`openInEditor`,
`apps/gpuix/src/nav/overlay.tsx` `MenuLabel`). No
parity number vs `4dcaca7` claimed; the group paints
only in the live file-actions menu, so seeded frames
are unchanged by construction.

## Gap

Detection already existed (`src/editors.rs`, for
onboarding's "Open files in" pick) but nothing opened
a file in an editor: the file-actions menu jumped
from the top-group separator straight to Open. v1
paints an "Open in" label, one row per installed
editor (the preferred one carrying ⌘⇧O), and a
separator, then Open; picking a row opens the file
at the caret line through the editor's URL scheme or
CLI and remembers it as the default
(`koko.files.editor`). PDFs get no group, only the
separator after Reload — which the port also lacked.

## Landed

- `src/editors.rs`: `open_in_editor` over a pure
  `plan` (v1 `openInEditor` arms). macOS: VS Code
  family scheme URLs, Zed/Sublime bundle CLIs with
  the open-the-app fallback when the CLI is missing,
  Xcode `xed --line`, Nova/BBEdit/TextMate URLs with
  component-encoded paths, JetBrains `open -na
  --args --line`, TextEdit plain. Windows: VS Code
  family through its scheme URL (`vscode://file/C:/…`,
  never a `.cmd` shim), Zed/Sublime exe with
  `file:line`, Default app to the system opener.
  Linux: `--goto` / `--line` / `file:line` tools,
  Default app likewise. Spawn is detached, no shell,
  Windows no-window; failures keep v1's sentences
  ("Check that it is installed" / "Check your
  default apps"). Scheme/default targets ride the
  existing `copy_file::open_file` (v1 `openTarget`).
- `src/dock.rs`: "Open in" label (v1 `MenuLabel`
  geometry/ink) + `file-open-<id>` rows between the
  top separator and Open, non-PDF only, live only,
  only with a resolvable absolute path and at least
  one detected editor; ⌘⇧O on the preferred editor
  (saved pick, else `default_editor`). Press reads
  the caret line from the buffer, saves the pick,
  opens, and lands failures in the notice pill like
  v1's toastProblem. PDF menu gains v1's separator
  after the top group.
- `src/onboarding.rs` (shared, minimal): the editor
  pref load/save are `pub(crate)` so the menu and
  onboarding share the one `koko.files.editor` store.
- Test: `open_plan_lands_at_the_line_per_platform`
  (Windows scheme URL + exe + default, Linux
  `--goto`/`--line`, macOS Zed CLI/fallback, Nova
  encoding, line floor).

## Owed still (named, not started)

- ⌘⇧O chord itself (the shortcut label paints; the
  key handler is a shell/keybinding seam, not dock
  paint). Linux login-shell PATH refresh for editor
  detection (v1 re-detects once the login shell
  answers; the port probes PATH + `~/.local/bin` +
  `/snap/bin` once).
- PDF Reload row and PDF folder-only breadcrumb (no
  PDF preview in the port); Reveal folder icon with
  a menu-icon pass; Send-to row; remote-file
  download before open/reveal/copy with the remote
  menus (the Open-in group likewise has no
  remote-machine guard yet: the port dock reads the
  local project, so no absolute path means no group).
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Archive entry visual hover tooltip, tab menu
  Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode yet), group label in
  the files header (r72-r79 lists, otherwise
  unchanged).

Gate: `rustfmt` on the touched files; targeted check
result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
