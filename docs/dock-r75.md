# Round 75 dock: file-menu Save row, silent path copies

Lane `feat/r75-dock`, base `a86dc7e`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r74.md`
owed/deviation list, v1 source at `4dcaca7` read as
text via gh api (`apps/gpuix/src/dock/Explorer.tsx`
FileViewer menu, `apps/gpuix/src/transcript/store.ts`
`copyText`). No parity number vs `4dcaca7` claimed
here; the menu paints only while open and seeded
scenes keep it closed, so seeded frames are unchanged
by construction.

## Gap

The editor file-actions menu started at Open. v1's
menu starts (non-PDF) with Save (`file-action-save`,
shortcut shown, `disabled={!buffer?.dirty ||
buffer.saving}`), then Wrap lines / Reopen as, a
separator, then Open / Reveal / Send-to / Copy file /
relative / absolute / contents. Two enablement
deviations sat in the ported rows: Copy file enabled
on any non-empty path where v1 disables with no
thread or a gone buffer (`disabled={!threadId ||
!!buffer?.gone}`), and Copy relative path disabled
on an empty path where v1 never disables it. And the
r74-noted deviation: Copy relative/absolute path
showed a notice pill ("Relative/Absolute path
copied.") where v1 `copyText` is silent and swallows
a clipboard failure.

## Landed

- `src/dock.rs`: Save row (`file-action-save`) first
  for non-PDFs, shortcut label shown, enabled only
  when the live buffer is dirty and not saving
  (`save_menu_enabled`), press runs the existing
  `save_file` (its own clean/saving/conflict guards
  still apply), followed by the menu separator in
  v1's position. Menu items gained an optional
  right-aligned shortcut label.
- Copy file enablement is v1's
  (`copy_file_menu_enabled`: thread open and file
  not gone, the port's `file_gone`); Copy relative
  path is always enabled as v1.
- Copy relative/absolute path are silent like v1
  `copyText`: no notice pill on success, clipboard
  failure swallowed. Copy file keeps its notice
  (v1 toasts that arm).
- Test: Save and Copy file enablement truth tables.

## Owed still (named, not started)

- Wrap lines checkbox and Reopen as encoding submenu
  (the rest of v1's top menu group; no wrap state or
  reopen-as read in the port yet); PDF Reload row
  (no PDF preview in the port); Open-in editor list;
  Reveal folder icon with a menu-icon pass; Send-to
  row; v1's auto-open of other binary/video files;
  remote-file download before open/reveal/copy with
  the remote menus.
- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`), tab menu Duplicate/Mute and Open
  in main, dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line, group label in the files header (r72-r74
  lists, otherwise unchanged).
- The header Save button the port paints while dirty
  has no v1 counterpart (v1 saves from this menu /
  chord only); left in place this round, removing it
  is a visible-behavior call for a later slice.

Gate: `cargo fmt` on the touched file; targeted test
result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
