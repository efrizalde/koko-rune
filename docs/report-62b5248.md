# Report: koko-rune `b3d40c1` vs v1 refs `62b5248` (0.4.2)

Round-4 pin+deliver lane, 2026-12-23. Pin chase first:
koko main is still `dfd123faff3396cf159d6f8f2823be26d35c2f52`
(2026-12-23T08:11:57Z, docs-only) — `dfd123f...main` compare
is identical, zero commits past it, so no code moved and
nothing to bump: refs stay `reference-62b5248/`, bundled
kokod pin stays `62b52489c48d3662eae1000b52d964bf8acfbd4e`
(`src/bundle.rs`, CI checkout, `docs/bundled-kokod.md`
unchanged). Latest code main remains 62b5248; dfd123f is
docs-only on top of it (see `docs/refs-62b5248.md`).
GitHub API rate limit had reset at chase time (4998/5000
core remaining), so the chase is a live read, not cached.

Measured: merged koko-rune main `b3d40c1` (round-3 lanes
on top of the `cb5f133` report: parity-sweep3, subpixel-aa
docs, picker-062, terminal-parity-062, edit-menu-062,
owed-round3), CI run 51355773798 green linux+windows
(fmt/clippy/test, headless snaps, bundled kokod at
62b5248, exe+installer, bundled-daemon smoke, silent
install/uninstall), unsigned. Snaps from that run's
`snaps` artifact (69 PNGs) copied to `parity/*.png`
(62 tracked files changed; dialog/onboarding-agents/
settings-devices/tasks-board snaps are gitignored `*.png`
and stay on disk only, as before).

Δ8 = % pixels within 8/255 per RGB channel, whole frame
1280×820, same definition as `xtask compare` (spot-checked
with the xtask binary: transcript-light 94.32,
dock-history-dark 90.40, picker-light 94.57,
palette-light 94.24 — all match). All 48 reference frames
under `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-62b5248/`
measured; dock's 7 tabs count as one surface, so 18 surfaces.

## Headline

- **18-surface mean 94.61%** (unrounded 94.6124) — **5.39%**
  behind (100 − mean). Up from 94.36 on these refs at
  `cb5f133` (previous revision of this report) and 93.32
  at the pin bump (`docs/refs-62b5248.md`). Biggest movers
  since `cb5f133`: tasks 95.04 → 96.37, picker
  93.38 → 94.48, palette 93.17 → 94.10, terminal
  92.83 → 93.21, onboarding 96.26 → 96.46, appearance
  94.57 → 94.74. Two surfaces dipped within noise:
  schedules 95.86 → 95.84, requests 94.39 → 94.38.
- **Per-image mean 93.87%** (unrounded 93.8735, 48 frames)
  — 6.13% behind, up from 93.65. Lower than the surface
  mean because dock (14 frames, worst surface) weights
  fully here.
- Not release-ready: Grope's Windows device test is still
  zero, build unsigned (SmartScreen may warn), and the owed
  list below is real. The number is seeded-scene parity,
  not "0.4.2 fully ported".

## Per-surface Δ8 (light / dark, surface mean, behind)

| surface | light | dark | mean | behind |
| --- | ---: | ---: | ---: | ---: |
| sidebar | 96.85 | 96.73 | 96.79 | 3.21 |
| composer | 96.81 | 96.70 | 96.75 | 3.25 |
| onboarding | 96.59 | 96.33 | 96.46 | 3.54 |
| tasks | 96.41 | 96.33 | 96.37 | 3.63 |
| schedules | 96.01 | 95.67 | 95.84 | 4.16 |
| settings-agents | 95.46 | 95.18 | 95.32 | 4.68 |
| settings-accounts | 94.97 | 94.92 | 94.95 | 5.05 |
| settings-appearance | 94.79 | 94.70 | 94.74 | 5.26 |
| picker | 94.57 | 94.40 | 94.48 | 5.52 |
| machines | 94.76 | 94.07 | 94.41 | 5.59 |
| requests | 94.52 | 94.25 | 94.38 | 5.62 |
| palette | 94.24 | 93.97 | 94.10 | 5.90 |
| transcript | 94.32 | 93.77 | 94.05 | 5.95 |
| settings-general | 93.71 | 93.61 | 93.66 | 6.34 |
| terminal | 93.28 | 93.15 | 93.21 | 6.79 |
| find | 93.16 | 92.83 | 93.00 | 7.00 |
| projects | 92.95 | 92.75 | 92.85 | 7.15 |
| dock (7 tabs) | — | — | 91.66 | 8.34 |

Dock tabs (light / dark, tab mean): files 92.98/92.94
(92.96), notes 92.17/91.98 (92.07), previews 92.06/91.99
(92.03), changes 91.88/91.72 (91.80), pulls 91.66/91.48
(91.57), editor 90.71/90.52 (90.61), history 90.71/90.40
(90.56, worst tab; history-dark is the worst frame in the
set).

Eye check (picker light, transcript light, dock-history
dark): picker panel sits right at v1 geometry with all
agent/model rows visible, no clipping; transcript
edited-files cards and dock history list with staged
subline read v1-like; no layout breakage. Remaining tells
are the known ones: dock editor/history text density
(LCD-fringe AA ceiling, `docs/text-aa.md`; subpixel AA
experiment measured and rejected, Hinted stays).

## Deliverables (from CI 51355773798 `koko-windows`)

- `~/workspace/koko-rune-windows-single.zip` — 52,831,775
  bytes, sha256
  `c6b9c18eb40a74582a48a4d6aef0453a4c57bbb5e05a4323d738a74e05e8c7a6`,
  contains exactly `koko-rune.exe` (133,492,736 bytes,
  kokod 62b5248 embedded). Double-click, own data/port/
  token, v1 untouched.
- `~/workspace/koko-rune-windows-installer.zip` —
  57,777,296 bytes, sha256
  `ae39bdf3e9fc0d6893714cce9ff3222a493e8e0658d2757ce9377dcedcb916e8`,
  contains exactly `koko-rune-setup.exe` (58,312,112
  bytes, per-user Inno, no admin, silent install/uninstall
  CI-tested).
- Both zips verified locally: single entry each, `unzip -t`
  clean, no JS/TS/Python (also CI-gated). Unsigned.

## Owed list

Parity iteration, worst first: dock history/editor tabs and
the dock set generally (91.66), projects (92.85), find
(93.00), terminal (93.21), settings-general (93.66).

Closed since the `cb5f133` report: picker 482px panel
geometry (25d03df), terminal pane parity (fc58319),
structural glyph/spacing sweep incl. tasks/palette
(64ba382, 6b57fb3), right-click edit menu with masked
secrets never cut/copy (524895c, v1 948c8db; residual:
AddSecret/secret-request/prompt/form-secret revealed
fields and note/quick-note title fields, not ported yet),
markdown Properties fold + `koko://` OS registration +
pull-follow poller (765533d, no v1 ref, unmeasured).

Carried from `docs/report-12f9ba8.md`, still owed:
accessibility speak search/find counts (414e30e, needs Rune
announcement API check), terminal exact Cmd chords at pane
hookup (2ca12ce), quote whole-character cap, machines
phase-timer verification; transcript live surface
(`Working for {elapsed}` + orbit loader, silence notice +
Stop/interrupt, settled run-summary phrases, work
hierarchy, rest of toolActivity); settings added-agents
section, harness-update records, Cursor SDK action,
pairing status/approval follow-up, onboarding external
links, expiry timezone conversion, Tools args textarea /
Escape-to-close. Pair/tools scenes have no v1 refs and are
not in the CI snap set — unmeasured. From 0.4.2
(`docs/v1-081d21c-delta.md`): inline-code double-click
selection (b17de2c, gated on Rune selection API), forge
mention guards with the PR-body surface (8f56a1c).

Release owed: Grope's Windows device test, code signing
(his cert decision), signed APK/mobile later.
