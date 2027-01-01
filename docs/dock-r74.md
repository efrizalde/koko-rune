# Round 74 dock: file-menu Copy contents

Lane `feat/r74-dock`, base `1f92ca2`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r73.md`
owed list ("Send-to and Copy contents rows"), v1
source at `4dcaca7` read as text via gh api
(`dock/Explorer.tsx` FileViewer menu,
`transcript/store.ts` `copyText`,
`packages/koko-client/src/mediaTypes.ts`
`isPdfFile`/`fileExtension`). No parity number vs
`4dcaca7` claimed here; the menu paints only while
open and seeded scenes keep it closed, so seeded
frames are unchanged by construction.

## Gap

The editor file-actions menu ended at Copy absolute
path. v1's last row is Copy contents (hidden for
PDFs, whose menu is Reload), disabled with no read
landed or a binary read (`disabled={!file ||
file.binary}` — a live buffer alone does not enable
it), copying the buffer text when a buffer exists
(unsaved edits included, read at press time via
`getBuffer`) else the read's content, silently:
`copyText` shows no toast and swallows a clipboard
failure.

## Landed

- `src/dock.rs`: `copy_contents_text` (buffer wins,
  else read content, `None` = v1's disabled state)
  and `is_pdf_path` (v1 `isPdfFile`: basename after
  either slash, leading/trailing dot is no extension,
  case-insensitive). The menu gains "Copy contents"
  (`file-action-copy-contents`) after Copy absolute
  path in v1's order, hidden for PDFs, press reads
  the current buffer/read and writes through the
  existing `write_clipboard_text`, silent on success
  and failure as v1.
- Test: buffer-over-disk, read fallback, no-read and
  binary disable despite a buffer, PDF name shapes
  (`.pdf`, `report.pdf.`, `report.pdf.txt` are not
  PDFs).

## Owed still (named, not started)

- Reveal row folder icon (`icon={N.folder}`) with a
  menu-icon pass over all rows; Send-to row; v1's
  auto-open of other binary/video files on open;
  remote-file download before open/reveal/copy (v1
  downloadFile) with the remote menus.
- Archive entry visual hover tooltip (`Tip` +
  `breakablePath`), tab menu Duplicate/Mute and Open
  in main, dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line, group label in the files header (r72/r73
  lists, otherwise unchanged).
- Pre-existing deviation noticed, not touched here:
  Copy relative/absolute path show a notice pill in
  the port where v1 `copyText` is silent.

Gate: `cargo fmt` applied, no drift outside the
touched file. The targeted local test did not finish
compiling inside a 20-minute cap under swarm load
(load ~25-33 on 1.5 shared CPUs; first attempt also
lost to a runtime restart), so no local test pass is
claimed; CI on push is the full compile/clippy/test
gate and was still running at lane return. Not
release-ready: unsigned, no device test.
