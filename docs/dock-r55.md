# Round 55 dock/editor: rich-Markdown + binary diff previews

Lane `feat/dock-r55`, base origin/main `e59b61c`.
Judge: v1 `a29d4c6` (re-verified still latest koko
main at lane start; pin = refs = bundled kokod)
`dock/Diff.tsx` FileDiff, `dock/MarkdownDiff.tsx`,
`dock/BinaryDiff.tsx`, `dock/binaryDiffInfo.ts` +
test, read as text.

Basics audit: dock parity is at the text-AA floor
(95.1386 worst surface, editor-dark 94.28 vs
a29d4c6; r49/r50 audits, no dock-local paint lever),
diff stage/discard + hunk verbs r51, multi-buffer
tabs + preview r53, editor find/replace r45. The
biggest contained owed slice was two dead surfaces:
the Rich Markdown display toggle persisted and
checked but no card ever painted the preview, and
every binary card painted one plain line. Both need
the same missing substrate — the diff commit range
plus the daemon diff-blob route — so they land
together.

## Landed

- Range substrate: `threads.diff` `from`/`to`/`repos`
  and `FileChange.repo` parsed (`DiffRange`,
  `diff_range_for` member-range pick, v1
  `binaryDiffInfo.ts`); `ChangesData.range` carries it
  to the dock.
- Blob seam: `DockFetch::DiffBlob` over HTTP
  `GET /threads/{id}/diff-blob?rev&path[&repo][&meta]`
  on its own thread like image fetch (a slow blob
  never stalls the WS loop), chunked/short-body
  checked, failures settle in v1 words (Markdown
  unavailable, binary side error), never a dock error
  line. The dock carries no machine id, so like its
  RPC legs this rides the local daemon origin; a
  remote thread's blob settles unavailable/error
  until the dock learns its machine.
- Rich Markdown card (v1 `MarkdownDiff`): Preview /
  Source segmented per card, Preview default; the
  document renders at the after revision (last
  version + "Deleted file. Showing the last version."
  when deleted), empty and unavailable arms verbatim,
  queued comments still show in Preview with the
  Comment start row Source-only, hunk rows Source
  only. The patch still loads under Preview, so
  Source and comment anchoring are instant.
- Binary meta card (v1 `BinaryDiff` meta view):
  status pill, detected kind, size summary, byte
  delta with v1 percent words, short blob ids,
  Inspect/Hide header hex dump with changed bytes
  tinted and ASCII gutter; added/deleted sides are
  missing without a fetch; no range keeps v1's plain
  "Binary file changed" line (period dropped to
  match v1). `formatBytes`/`formatByteDelta`/
  `parseHex`/`formatHexRows`/`binaryStatusLabel`/
  `isImageFilePath` ported 1:1.
- Tests mirror `binaryDiffInfo.test.ts` case for
  case plus range/repo/meta parse, and a dock test
  queues/settles Markdown + binary legs (added side
  never fetches, Source/Preview refetch-free, hex
  toggle).

Seeded scenes never open the diff tab, so seeded
paint is unchanged by construction; no Δ8 movement
claimed, dock 95.1386 / editor-dark 94.28 vs
a29d4c6 stands.

## Owed still

- Image diff compare (side-by-side / overlay +
  opacity steps, `fitImageBox`): raster files paint
  the meta view until the image paint seam lands in
  cards.
- Remote-thread blobs (dock machine id), blob cache
  across cards (v1 96-entry), double-click pin /
  Open-in-new-tab, tab drag/menu/persistence, dock
  resize, commit-history picker in tab, PR detail,
  artifact webview, Notes page (behaviors-r49 §5).

Not release-ready: unsigned, no device test.
