# v1 reference captures at `93f0ef2` (v0.4.4)

Pin chase `9df1351` ->
`93f0ef2566fe1a6571210f5c6392030e36190c8e` (koko main
moved again during the 9df1351 capture, verified
2026-12-24 ~19:55 WIB). Delta 4 commits, 5 files,
PR #1724: desktop transcript opens saved images from
Read filenames (`ThreadImage.tsx`, `WorkRun.tsx`,
image fixture/shots), client reconnect does not repeat
a timed-out call on an open socket (`client.ts`). No
daemon/wire/seed/version change; version stays 0.4.4.
Same seeded scenes as 9df1351 (`docs/refs-9df1351.md`,
mean 95.7057 vs those refs — stale-pin once these
land). Branch stays `feat/refs-9df1351`; workflow
triggers keep that branch, cache key
`refs-addon-93f0ef2-v1`.

Port owed: Read-filename saved-image preview in
transcript work rows; reconnect no-repeat of timed-out
calls on open socket (client logic).
