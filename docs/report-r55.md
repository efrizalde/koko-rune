# Report: r55 merged vs koko `a29d4c6` — 2026-12-28

Pin/judge: koko `a29d4c69c679027fd5a746fcc98b6c1097970745`
(v0.5.2) = pin = refs = bundled kokod, re-verified
still latest koko main at merge, at CI fix, and at
report time. No chase owed; every number and zip
below is measured/built against `a29d4c6`.

r55 lanes merged on r54 `e59b61c` to `bf2682a`
(dialogs, composer, machines, seeded, dock, termfind,
tasks, settings, pals, deliver merges; lane detail in
`docs/*-r55.md`): update-run phases/retry/persistence,
startup recovery card + crash-offer announcer, dock
rich-Markdown/binary diff previews, Pals chat-apps
NumberField/spinner/`problemSentence` refusals,
settings Projects select popovers, tasks drag reorder
+ mouse pick, terminal busy-guard/reduced-motion/find
reading-row jump, composer queued actions hide-at-rest
+ labelled Steer pill, seeded new-surface capture
scenes (worktree groups, Storage worktrees, Usage
Profile; 127 -> 136 CI snaps with startup-failed).

## CI fix on top of the merges

`bf2682a` CI `52209501549` linux RED: fmt + clippy
green, `cargo test --workspace` 811 passed / 1 failed
— `queued_actions_hide_at_rest_and_steer_pill_reveals_on_hover`,
lone row rest x = focus x = 1156. Fixes landed on
main: park pointer + clear hover/focus (`aa04fe8`),
hidden queued actions offset past the 52px right
column (`61fbff9`), settle frames (`a3e1bad`,
diagnostics `f36207c`/`ed9c31d`/`73cfd8a`), and the
lone-row probe moved to a fresh seeded runtime
(`f673f60`) — reusing the clicked runtime froze row
b's presented geometry at rest in CI (edit/remove/
steer/preview identical rest vs focus), while a clean
lone-row seed reveals on focus honestly. Superseded
windows jobs were cancelled, not waited on.

CI on `f673f60` (main): run `52216343666` completed
success — linux (fmt, clippy `-D warnings`, test,
no-JS/TS/Python gate, snap capture) and windows
(bundled kokod built from pin `a29d4c6`, previous
kokod v0.3.2 upgrade smoke, exe with kokod embedded,
package single + installer, daemon smoke own
dir/port, kokod upgrade path, silent
install/uninstall, artifact upload).

## Exact re-measure vs a29d4c6 refs

Seeded snaps from linux CI `52215441257` `snaps`
artifact (136 scenes; paint identical to `f673f60`,
which changes only the lone-row test). Refs: 48 PNGs
`parity/*/reference-a29d4c6/`. Δ8/255 whole-frame
1280x820, 48 frames, per-frame 2dp, 18 surfaces,
`xtask compare` per frame — same method as r54.

- **18-surface mean 96.4077% — 3.5923 behind**
- **per-image mean 96.0904% — 3.9096 behind**
- worst surface dock 95.1386 (editor-dark 94.28,
  worst frame), find 95.5550, projects 95.6700,
  transcript 95.7250, terminal 95.7500,
  settings-general 95.8150, best composer 98.0150
  (98.12/97.91, best frame composer-draft light).

Frame-for-frame identical to r54: r55 seeded paint
changes are the new surfaces, which have capture
scenes but no v1 refs yet and are not in the
48-frame denominator. Residual is glyph phase/weight
text AA; literal 100 unreachable.

## Windows zips

Refreshed from green CI `52216343666` on `f673f60`,
`koko-windows` artifact copied byte-identical to:

- `~/workspace/koko-rune-windows-single.zip`
  61,347,196 B, sha256
  `cb1e04eb602c8b6c982aa598a13d75a728ba4a91d86a97a9194984dcf68cad54`
  — exactly one entry `koko-rune.exe`
  (157,065,728 B, PE MZ, security directory empty =
  unsigned), double-click, bundled kokod `a29d4c6`
  auto-started, own KokoRune data/port/token. Full
  pin string present in exe bytes; old `7d6028d`
  absent. `unzip -t` clean.
- `~/workspace/koko-rune-windows-installer.zip`
  65,835,697 B, sha256
  `25ce8551ceb912e6f3e901b8331f54b18845df7bae900d278c2451bfbfd5ce86`
  — exactly one entry `koko-rune-setup.exe`
  (66,369,038 B), per-user Inno Setup, no admin.
  `unzip -t` clean.

Supersedes the r54-code zips from `fff8dff` (single
`1701ae4c…`, installer `4ca430a6…`). Unsigned
(SmartScreen expected).

## Owed

- Grope device/scroll retest of this build.
- r56 round in flight (12 lanes off `bf2682a`):
  federation painting/MachinesFooter/second-machine,
  Pals depth, settings popovers/material, composer
  queued tray, dock PR/Notes/webview, seeded v1 refs
  for the new `a29d4c6` surfaces.
- Text-AA residual (3.5923 behind).

Not release-ready: unsigned, no device test.
