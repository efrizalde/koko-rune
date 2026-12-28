# Round 59 dock: artifact preview names its fallback

Lane `feat/docknotes-r59`, base main `2d39651`
(pin `74e7be7`, parity 96.4961/96.2044).
Judge: v1 dock Artifacts Preview + `artifactFallback.ts`
webview-ticket/browser-fallback leg, as recorded in
docs/dock-r57.md and docs/dockpr-r58.md. Dock PR files
not touched.

Audit: Notes pane sections/counts/spoken/editor landed
r37+; the contained owed slice in Notes/artifact depth
was artifact preview honesty. Preview (card verb and
Preview file) silently opened the inert HTML text
preview — Rune has no webview substrate, so scripts
never ran, and nothing said so or offered a way to
actually run the artifact short of publishing it.
The generic HTML footer ("Scripts, links and images
are off") did not name the missing webview, and an
unpublished artifact had no open-in-browser route.

## Landed

- Preview origin: both Preview verbs go through
  `Dock::artifact_preview_open`, which records the
  source path (`artifact_preview`, cleared on context
  reset) and opens the file tab as before (HTML opens
  in Preview). Seeded presses stay inert.
- Honest footer: when the open HTML file is the
  artifact origin, the preview footer reads "Static
  preview — no webview here yet, so scripts don't
  run." instead of the generic read-only line. No
  webview is faked.
- Browser fallback: that footer gains "Open in
  browser" when the source resolves against the local
  project root; it queues the source `file://` URL on
  the existing `open_url_pending` external opener
  (same leg as Open in Claude / Share). Relative path
  with no local root paints no button and queues
  nothing — no guessed path. A different open file
  never inherits the verb.
- `artifact_browser_url`: absolute against the project
  root via `copy_file::absolute_file`, escaped via
  `copy_file::file_uri`, Windows separators and drive
  colon spelled as `file:///C:/...`.

Seeded paint unchanged by construction (origin is
`None` in seeded scenes; card verbs and panes paint
as before) — no Δ8 claimed, parity stands at
96.4961/96.2044 vs pin `74e7be7`.

## Tests

`artifact_preview_names_fallback_and_opens_browser`:
origin recorded + HTML opens in Preview, browser verb
queues the escaped `file://` URL, switching files
drops the verb, Windows-drive / absolute / no-root
URL spelling.

Gate: rustfmt clean on the changed file locally;
local cargo skipped (memory-bound swarm), CI is the
gate.

## Owed still

- Real artifact preview webview ticket (substrate
  gap — Rune has no webview; this slice is the honest
  fallback, not the preview).
- Notes page/gallery (filters/display/search/pin/
  delete/restore/move/recently-deleted/outline/
  thumbnails), rich note editor, quick-draft
  persistence, "Note saved" Open action.
- Image diff compare, dock resize (behaviors-left §5).

Not release-ready: unsigned, no device test.
