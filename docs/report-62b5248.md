# Report: koko-rune `cb5f133` vs v1 refs `62b5248` (0.4.2)

Round-3 pin+deliver lane, 2026-12-23. Pin chase first:
koko main is still `dfd123faff3396cf159d6f8f2823be26d35c2f52`
(2026-12-23T08:11:57Z, docs-only) — `dfd123f...main` compare
is identical, zero commits past it, so no code moved and
nothing to bump: refs stay `reference-62b5248/`, bundled
kokod pin stays `62b52489c48d3662eae1000b52d964bf8acfbd4e`
(`src/bundle.rs`, CI checkout, `docs/bundled-kokod.md`
unchanged). Latest code main remains 62b5248; dfd123f is
docs-only on top of it (see `docs/refs-62b5248.md`).
GitHub API rate limit had reset at chase time (4960/5000
core remaining), so the chase is a live read, not cached.

Measured: merged koko-rune main `cb5f133` (round-2 lanes
on top of the `2537f3c` report: dock-062, lane-mid-062,
usage-limits, terminal-062, projects-062, agents-dark-062,
ordered-list-062, palette-order-062), CI run 51325269934
green linux+windows (fmt/clippy/test, headless snaps,
bundled kokod at 62b5248, exe+installer, bundled-daemon
smoke, silent install/uninstall), unsigned. Snaps from
that run's `snaps` artifact (69 PNGs) copied to
`parity/*.png` (60 tracked files changed; dialog/
onboarding-agents/settings-devices/tasks-board snaps are
gitignored `*.png` and stay on disk only, as before).

Δ8 = % pixels within 8/255 per RGB channel, whole frame
1280×820, same definition as `xtask compare` (spot-checked
with the xtask binary: transcript-light 94.27,
dock-history-dark 90.27, sidebar-light 96.84,
palette-light 92.38 — all match). All 48 reference frames
under `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-62b5248/`
measured; dock's 7 tabs count as one surface, so 18 surfaces.

## Headline

- **18-surface mean 94.36%** (unrounded 94.3584) — **5.64%**
  behind (100 − mean). Up from 94.07 on these refs at
  `2537f3c` (previous revision of this report) and 93.32
  at the pin bump (`docs/refs-62b5248.md`). No surface went
  down; biggest movers since `2537f3c`: picker
  92.57 → 93.38, dock 90.90 → 91.53, projects
  92.22 → 92.73, palette 92.68 → 93.17, terminal
  92.34 → 92.83, transcript 93.47 → 93.94, composer
  96.31 → 96.75, sidebar 96.39 → 96.78.
- **Per-image mean 93.65%** (unrounded 93.6513, 48 frames)
  — 6.35% behind, up from 93.28. Lower than the surface
  mean because dock (14 frames, worst surface) weights
  fully here.
- Not release-ready: Grope's Windows device test is still
  zero, build unsigned (SmartScreen may warn), and the owed
  list below is real. The number is seeded-scene parity,
  not "0.4.2 fully ported".

## Per-surface Δ8 (light / dark, surface mean, behind)

| surface | light | dark | mean | behind |
| --- | ---: | ---: | ---: | ---: |
| sidebar | 96.84 | 96.72 | 96.78 | 3.22 |
| composer | 96.81 | 96.70 | 96.75 | 3.25 |
| onboarding | 96.21 | 96.31 | 96.26 | 3.74 |
| schedules | 96.03 | 95.69 | 95.86 | 4.14 |
| settings-agents | 95.46 | 95.18 | 95.32 | 4.68 |
| tasks | 95.09 | 94.99 | 95.04 | 4.96 |
| settings-accounts | 94.98 | 94.93 | 94.95 | 5.05 |
| settings-appearance | 94.62 | 94.53 | 94.57 | 5.43 |
| machines | 94.76 | 94.07 | 94.41 | 5.59 |
| requests | 94.52 | 94.25 | 94.39 | 5.61 |
| transcript | 94.27 | 93.62 | 93.94 | 6.06 |
| settings-general | 93.69 | 93.59 | 93.64 | 6.36 |
| picker | 93.60 | 93.16 | 93.38 | 6.62 |
| palette | 92.38 | 93.95 | 93.17 | 6.83 |
| find | 93.10 | 92.67 | 92.89 | 7.11 |
| terminal | 92.91 | 92.75 | 92.83 | 7.17 |
| projects | 92.89 | 92.56 | 92.73 | 7.27 |
| dock (7 tabs) | — | — | 91.53 | 8.47 |

Dock tabs (light / dark, tab mean): files 92.86/92.81
(92.83), notes 92.04/91.85 (91.95), previews 91.93/91.86
(91.90), changes 91.75/91.59 (91.67), pulls 91.54/91.36
(91.45), editor 90.58/90.39 (90.48), history 90.58/90.27
(90.43, worst tab; history-dark is the worst frame in the
set).

Eye check (transcript light, dock-history dark): framing,
edited-files cards, monochrome glyph set, dock history
list with staged subline all read v1-like; no layout
breakage. Remaining tells are the known ones: palette
light still trails dark by 1.57, dock editor/history text
density (LCD-fringe AA ceiling, `docs/text-aa.md`).

## Deliverables (from CI 51325269934 `koko-windows`)

- `~/workspace/koko-rune-windows-single.zip` — 52,703,382
  bytes, sha256
  `b62b115260583169cf96258fc6062144f978684d7405a41036e225e24023519b`,
  contains exactly `koko-rune.exe` (133,110,784 bytes,
  kokod 62b5248 embedded). Double-click, own data/port/
  token, v1 untouched.
- `~/workspace/koko-rune-windows-installer.zip` —
  57,667,415 bytes, sha256
  `100926a77d942eb2415d84d0c2b55e3152b529cdd1ca2158e0bb3aa725721c60`,
  contains exactly `koko-rune-setup.exe` (58,202,297
  bytes, per-user Inno, no admin, silent install/uninstall
  CI-tested).
- Both zips verified locally: single entry each, `unzip -t`
  clean, no JS/TS/Python (also CI-gated). Unsigned.

## Owed list

Parity iteration, worst first: dock history/editor tabs and
the dock set generally (91.53), projects (92.73), terminal
(92.83), find (92.89), palette light (92.38).

Closed since the `2537f3c` report: ordered-list parsing +
wider list indent (3c56f23, v1 3f2a802), palette
newest-first tiers + Notes/Themes groups (d420178), usage
Limits tab over live `usage.limits` (2769ed2, no v1 ref,
unmeasured), find jump target/reveal (f45b626).

Carried from `docs/report-12f9ba8.md`, still owed:
accessibility speak search/find counts (414e30e, needs Rune
announcement API check), right-click edit menu on raw/secret
fields (948c8db, masked fields never cut/copy), terminal
exact Cmd chords at pane hookup (2ca12ce), markdown
Properties fold (429202e, no front-matter surface yet),
quote whole-character cap, machines phase-timer
verification; transcript live surface (`Working for
{elapsed}` + orbit loader, silence notice + Stop/interrupt,
settled run-summary phrases, work hierarchy, rest of
toolActivity); settings added-agents section, harness-update
records, Cursor SDK action, pairing status/approval
follow-up, onboarding external links, expiry timezone
conversion, Tools args textarea / masked secret inputs /
Escape-to-close. Pair/tools scenes have no v1 refs and are
not in the CI snap set — unmeasured. From 0.4.2
(`docs/v1-081d21c-delta.md`): inline-code double-click
selection (b17de2c, gated on Rune selection API), forge
mention guards with the PR-body surface (8f56a1c).

Release owed: Grope's Windows device test, code signing
(his cert decision), signed APK/mobile later.
