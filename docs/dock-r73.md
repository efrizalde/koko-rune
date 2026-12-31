# Round 73 dock: file-menu Open / Reveal

Lane `feat/r73-dock`, base `8e90eed`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r72.md`
owed list ("File-menu Open / Reveal items ... same
arm, next surfaces"), v1 source at `4dcaca7` read as
text via gh api (`dock/Explorer.tsx` FileViewer menu,
`platform/os.ts` osLabels/revealCommands/revealPath,
`transcript/threadFiles.ts` actOnThreadFile). No
parity number vs `4dcaca7` claimed here; the menu
paints only while open and seeded scenes keep it
closed, so seeded frames are unchanged by
construction.

## Gap

The editor file-actions menu painted only the three
Copy rows. v1's menu order is Open, Reveal (host
label: "Reveal in Finder" / "Show in Explorer" /
"Show in Files", folder icon), Send-to, then Copy
file / relative / absolute / contents; Open and
Reveal disable with no thread open
(`disabled={!threadId}`) and run
`actOnThreadFile(threadId, absolutePath ?? path,
'open' | 'reveal')`. The open arm landed in r72
behind "Open outside Koko"; the reveal arm
(`revealPath`/`revealCommands`) did not exist: macOS
`open -R`, Windows Explorer `/select,"path"` verbatim
(link refused: "Showing a file needs a path on this
computer."), Linux FileManager1 `ShowItems` with the
file URI then `xdg-open`/`gio open` on the folder.
A file deleted since listing opens its folder instead
(v1 ENOENT arm).

## Landed

- `src/copy_file.rs`: `reveal_label` (v1 osLabels),
  `reveal_commands` per platform (v1 refusals
  verbatim), `reveal_file` runner with the
  deleted-file parent-folder arm; the r72 open runner
  is now the shared `run_open_commands` (Windows
  spawn-only, elsewhere exit-checked, 10s timeout,
  per-arm missing-opener sentences).
- File-actions menu: "Open" (`file-action-open`) and
  the host reveal label (`file-action-reveal`) above
  Copy file, in v1's order, disabled with no thread
  open; presses resolve against the project root like
  Copy file, failures land in the notice pill, success
  silent as v1. The reveal row carries no folder icon
  yet: the port's menu item paints label-only for
  every row, so an icon on one row would misalign the
  rest — owed with a menu-icon pass, named below.
- Tests: reveal labels, per-platform reveal_commands
  (macOS `-R`, Windows select + link refusal, Linux
  ShowItems URI escaping + folder fallbacks).

## Owed still (named, not started)

- Reveal row folder icon (`icon={N.folder}`) with a
  menu-icon pass over all rows; Send-to and Copy
  contents rows; v1's auto-open of other binary/video
  files on open; remote-file download before
  open/reveal/copy (v1 downloadFile) with the remote
  menus.
- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`), tab menu Duplicate/Mute and Open
  in main, dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line, group label in the files header (r72 list,
  otherwise unchanged).

Gate: `cargo fmt` applied to touched files (one
pre-existing fmt drift in `src/transcript.rs` left
untouched); targeted test result in the lane report.
CI on push is the full compile/clippy/test gate; no
CI-green claim here. Not release-ready: unsigned, no
device test.
