# Round 84 dock: Reveal folder icon in the file-actions menu

Lane `feat/r84-dock`, base `03dc0db`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r83.md`
owed list ("Reveal folder icon with a menu-icon
pass"), v1 source at `4dcaca7` read as text via gh
api (`apps/gpuix/src/dock/Explorer.tsx` FileViewer
menu, `apps/gpuix/src/nav/overlay.tsx` MenuItem,
`apps/gpuix/src/nav/glyphs.ts` `folder`).

## Gap

v1's Reveal row is the one ported file-actions row
with a leading icon (`icon={N.folder}`, folder-01);
MenuItem paints it 16px with an 8px gap, ink 0.8
enabled and iconTertiary disabled. The port painted
Reveal label-only like every other row, so its label
sat 24px left of v1's and the row read as plain text.

## Landed

- `src/dock.rs`: `file_action_icon` maps the Reveal
  key to the existing `FOLDER` glyph (the tree's
  closed-folder mark) and every other ported row to
  no icon, matching v1's menu (Save, Reload, Open,
  Copy rows are label-only there too).
- `src/dock.rs`: the file-actions `item` row paints
  that icon at 16px with v1's 8px gap when present;
  ink is the port's menu-icon `dim(0.62)` enabled
  (as the + menu paints its icons) and `dim(0.34)`
  disabled. Rows without an icon are unchanged
  except the now-explicit gap, which only separates
  label from shortcut as before.
- Test: `file_menu_reveal_alone_carries_the_folder_icon`.

Seeded scenes keep the menu closed, so no parity
number vs `4dcaca7` is claimed from this lane.

## Owed still (named, not started)

- Send-to row with its sendTo icon (needs the
  machines list and `files.send` in the dock; v1
  renders nothing with a single machine), and the
  remote-file download before open/reveal/copy with
  the remote menus.
- A real multi-language syntax document (v1 parses
  per language on a worker; the port's `highlight` is
  the Rust-shaped tiny tint the seeded/read-only rows
  already use, so live and read-only now agree with
  each other, not yet with v1 on non-Rust files).
- Linux login-shell PATH refresh for editor
  detection; remote-machine guard on the open-in
  chord/menu group.
- The PDF preview itself.
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Archive entry visual hover tooltip, tab menu
  Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode yet), group label in
  the files header (r72-r83 lists, otherwise
  unchanged).

Gate: `cargo fmt` clean on the touched file; targeted
check/test result in the lane report. CI on push is
the full compile/clippy/test gate; no CI-green claim
here. Not release-ready: unsigned, no device test.
