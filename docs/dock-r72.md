# Round 72 dock: "Open outside Koko" on the binary note

Lane `feat/r72-dock`, base `ea26ffd`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r71.md`
owed list ("Held-file 'Open outside Koko' action on the
binary note (v1 `openOutsideAction`): owed with the
outside-open arm"), v1 source at `4dcaca7` read as text
via gh api (`dock/Explorer.tsx` openOutsideAction,
`dock/parts.tsx` DockEmpty action, `platform/os.ts`
windowsTarget/openCommands, `transcript/threadFiles.ts`
actOnThreadFile). No parity number vs `4dcaca7` claimed
here; the button paints only live (seeded guard), so
seeded frames are unchanged by construction.

## Gap

A held archive/office document painted the DockEmpty
note with no way out: the deliberate open-outside step
v1 keeps on that note did not exist, and neither did
the outside-open arm behind it. v1 shows a secondary
sm button (`file-open-outside`, "Open outside Koko")
centred under the body (gap 8 + marginTop 8) when a
thread is open and the file is held
(`!opensOutsideOnOpen`); a listed archive gets no
button (it opens from the file menu). The press runs
`actOnThreadFile(threadId, path, 'open')` ->
`openTarget`: macOS `open`, Linux `xdg-open` then
`gio open`, Windows Explorer for a local-drive path,
`rundll32 url.dll,FileProtocolHandler` for
web/mail/phone/editor links, Explorer `/select,` reveal
instead of running programs/scripts/shortcuts
(RUNNABLE_EXTENSIONS + PATHEXT, trailing dots/spaces
stripped), and refusals for other schemes, network/
device paths, relative paths, and illegal characters.

## Landed

- `src/copy_file.rs` (the existing local-path OS seam):
  `windows_target` (pure, v1 refusals verbatim),
  `open_commands` per platform, `open_file` runner —
  Windows spawn-only (Explorer exits 1 even on success,
  v1 ignoreExit; `/select,"path"` passed verbatim via
  `raw_arg`), elsewhere exit-checked with v1's 10s
  timeout and missing-opener sentence. `Cmd` gains
  v1's `verbatim` flag; `Env` gains `PATHEXT`.
- `dock_empty_action`: DockEmpty's optional action
  under the body at mt 8; `dock_empty` delegates, so
  existing callers are unchanged.
- Binary note: secondary "Open outside Koko" button
  (`file-open-outside`) when live, a thread is open,
  and the file is held; press resolves against the
  project root like Copy file and failures land in the
  notice pill (success silent, as v1). The press is
  synchronous, so v1's busy/re-entry guard has no frame
  to paint.
- Tests: windows_target open/reveal (slash
  normalisation, trailing-dot runnable, PATHEXT), link,
  six refusals, and per-platform open_commands.

## Owed still (named, not started)

- File-menu Open / Reveal items and v1's auto-open of
  other binary/video files on open: same arm, next
  surfaces; remote-file download before open (v1
  downloadFile) with the remote menus.
- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`), tab menu Duplicate/Mute and Open
  in main, dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line, group label in the files header (r71 list,
  otherwise unchanged).

Gate: `cargo fmt` applied; clippy/test result in the
lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here.
Not release-ready: unsigned, no device test.
