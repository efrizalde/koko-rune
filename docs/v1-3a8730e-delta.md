# v1 delta `f568c48` -> `3a8730e` (v0.4.6)

Audited 2026-12-25 via GitHub compare API:
`f568c48a088ddc6cb621a058edb413df64563601` ->
`3a8730e9bbb70a4644c31d86534159748ba04df5` (koko main,
merge PR #1780, re-verified main at lane start
2026-12-25 09:23 WIB). 19 commits, 38 files: three
feature PRs (#1759, #1777, #1779) + release bump
0.4.5 -> 0.4.6 (#1780, CHANGELOG + releaseHistory +
version strings). Bundled kokod pin and refs capture
target move to 3a8730e together in this lane
(`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`, five
`refs-*.yml` + `tools/refs/` harness, trigger branch
`feat/pin-3a8730e`, cache `refs-addon-3a8730e-v1`,
`reference-3a8730e/` dirs). Seed version strings move
0.4.5 -> 0.4.6 (`xtask/src/seed.rs`) so seeded scenes
match the new refs. Parity stays labelled vs 04b022b
refs until the 3a8730e capture lands and is
re-measured (`docs/refs-3a8730e.md`); no parity number
in this lane is vs f568c48 or 3a8730e.

## Desktop-visible

- #1759 archive/office open guard: archives and office
  documents no longer open in an outside app on their
  own (`previewFiles.ts` `opensOutsideOnOpen` +
  `binaryFileNote`); the binary pane names kind + size
  ("Archive file / 1.5 KB. Koko does not preview
  archives yet, and nothing in this file has been
  unpacked." / "Office document / ... no macros or
  scripts in this file have run.") and offers a
  deliberate "Open outside Koko" button (busy while a
  remote file downloads). **Ported in this lane**: pure
  extension sets, size label, note copy, binary pane
  title+body, unit test mirroring v1's. Rune has no
  outside-open arm at all yet, so nothing auto-opens —
  the hold holds by absence; the deliberate button is
  owed with that arm, not faked.
- #1779 tab cycling rebindable: `next-tab` /
  `previous-tab` join the bindable commands (defaults
  Ctrl+Tab / Ctrl+Shift+Tab, context "Thread tabs"),
  leave the fixed built-in chord list, and the key
  handler reads the recorded chords (bare hand-edited
  chord does not steal typing; customized chord reaches
  the app from a focused terminal; palette keeps its
  own Ctrl+Tab step). **Partly ported**: Settings >
  Keyboard lists the pair with shipped defaults. Rune
  has no bindable-command/rebind engine and no
  split-pane tab groups to cycle (dock tabs only), so
  rebind + cycle target are owed with that engine —
  named, not faked. Palette Ctrl+Tab already matches.
- #1777 locate missing main folder: folders dialog
  asks `projects.roots.preview` on open; a missing main
  folder paints warning icon + "Missing on this
  computer. Locate its new home." + Locate… button
  (feature `projects.roots.locate_main.v1`), calling new
  RPC `projects.locate_main` {project_id, path, draft?}
  via folder picker or remote browse; without the
  feature, "Restore the folder and reopen." Preview
  result gains `main_missing`. **Owed**: rune has no
  folders dialog or roots RPC yet (owed since the
  f568c48 folders delta); daemon half rides the kokod
  pin. Client port lands with the folders dialog.

## Daemon / RPC (ride the kokod pin)

- `projects.locate_main` + `main_missing` +
  `projects.roots.locate_main.v1` feature (above).
- CLI folders command + remote tests; stale default
  dropped from preview snapshot; semantic-merge CI
  repair; theme derived-cache cap test. Daemon-side,
  pin.

## Mobile-only / no-op

Mobile project-folders locate half and app.json /
package.json version bumps: skip, no desktop surface.
GUIDE/settings-sections/translucency-test wording:
no rune surface change. Release history JSON is v1
About data; rune About shows build + daemon version
only — owed if a release-history surface lands.
