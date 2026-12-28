# Report: r56+r57+r58 landed, pin chased to `74e7be7` — 2026-12-28

## Stage 1: land

`merge/r58` `ec74f66` (81 commits over r55 main
`b49f2c2`: r56+r57+r58 lanes — federation painting/
MachinesFooter/glyph persistence, Pals depth,
settings select popovers, composer queued tray,
dock PR/issue detail + notes, tasks tray pickers/
send prefs, terminal/find fixes, v0.5.2 seeded
capture wiring; lane detail in `docs/*-r5{6,7,8}.md`)
fast-forwarded to main, no force. CI run
`52266874120` on `ec74f66` completed success —
linux (fmt, clippy `-D warnings`, tests, no-JS/TS/
Python gate, 157 snaps) and windows (bundled kokod
from pin `a29d4c6`, upgrade smoke, exe with kokod
embedded, single + installer, daemon smoke own
dir/port, silent install/uninstall).

## Exact re-measure vs `a29d4c6` refs

Seeded snaps from CI `52266874120` linux `snaps`
artifact vs the 48 `parity/*/reference-a29d4c6/`
frames, Δ8/255 whole-frame 1280x820, `xtask compare`
per frame, same method as r54/r55 (method validated
by reproducing r54's 96.4077/96.0904 frame-for-frame
from its snaps before trusting this run):

- **18-surface mean 96.4961% — 3.5039 behind**
- **per-image mean 96.2044% — 3.7956 behind**
  (r55: 96.4077 / 96.0904; +0.0884 / +0.1140)
- worst dock 95.3293 (editor-dark 94.48 worst
  frame), find 95.6700, projects 95.7900,
  transcript 95.8450, settings-general 95.8550,
  terminal 95.8600, best composer 98.1350
  (draft light 98.24 best frame), sidebar 97.8500.

Residual still glyph phase/weight text AA; literal
100 unreachable. Six v0.5.2 surfaces seeded/snapped
but outside the 48-frame denominator until v052
refs land.

## Windows zips (stage 1)

Refreshed from green CI `52266874120` on `ec74f66`,
`koko-windows` artifact copied byte-identical:

- `~/workspace/koko-rune-windows-single.zip`
  61,545,239 B, sha256
  `d79f055d2d8fc61880323612916b084d5827f7af64b51338060cf1e267ccfbb8`
  — exactly one entry `koko-rune.exe`
  (157,713,920 B, PE MZ), double-click, bundled
  kokod `a29d4c6` (full pin string present in exe
  bytes), own KokoRune data/port/token.
  `unzip -t` clean.
- `~/workspace/koko-rune-windows-installer.zip`
  65,967,542 B, sha256
  `a18ba1b3cc025230d44c3cbdf1ce979a62d3079ffa2b9d5a6a7e068b5e8d5f42`
  — exactly one entry `koko-rune-setup.exe`
  (66,500,665 B), per-user Inno Setup, no admin.
  `unzip -t` clean.

Unsigned (SmartScreen expected). Superseded by the
stage-2 pin-chase build once its CI is green.

## Stage 2: pin chase `74e7be7`

Koko main moved +2 past `a29d4c6` to
`74e7be7a99174d0623fcc649bb1d56e2dfcc3be3`; delta is
`.gitleaksignore` only, no app/daemon/protocol
change, nothing to port. Pin/bundled/capture sites
moved together; refs frames keep `a29d4c6`
provenance and remain the judge (identical app
code). Detail: `docs/refs-74e7be7.md`.

## Owed

- Stage-2 CI green, then refresh zips from it
  (build = pin-chase head, bundled kokod `74e7be7`).
- Dispatch `refs-v052`, land v0.5.2 refs, grow
  denominator.
- r59 round: federation second-machine, Pals depth,
  settings popovers/material, composer tray, dock
  PR/Notes/webview, worst-surface parity.
- Grope device/scroll retest. Not release-ready:
  unsigned, no device test.
