# Report: koko-rune `371ef7e` vs v1 refs `12f9ba8` (0.4.1)

Exact finisher measurement, 2026-12-23. koko-rune main
`371ef7e` (refs-12f9ba8 + transcript 92.80 + settings-agents
91.73 + pair/tools + icon registry merges), CI run
51284161426 green linux+windows (fmt/clippy/test, headless
snaps, bundled kokod built at 12f9ba8, exe+installer,
bundled-daemon smoke, silent install/uninstall), unsigned.
Snaps from that run's `snaps` artifact (69 PNGs), copied to
`parity/*.png` (40 tracked files changed; dialog/onboarding-
agents/tasks-board/settings-devices snaps are gitignored
`*.png` and stay on disk only, as before).

Δ8 = % pixels within 8/255 per RGB channel, whole frame
1280×820, same definition as `xtask compare` (spot-checked:
transcript-light 92.91, settings-agents-dark 90.48,
dock-history-dark 86.47, picker-light 92.78 — all match).
All 48 reference frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-12f9ba8/`
measured; dock's 7 tabs count as one surface, so 18 surfaces.

## Headline

- **18-surface mean 93.75%** (unrounded 93.7491) — **6.25%
  behind** (100 − mean). Crosses the 93.5 gate vs the
  12f9ba8 pin for the first time; previous re-measure on
  these refs was 93.32 (`docs/refs-12f9ba8.md`).
- **Per-image mean 92.85%** (unrounded 92.8475, 48 frames)
  — 7.15% behind. Lower than the surface mean because dock
  (14 frames, worst surface) weights fully here.
- Not release-ready: Grope's Windows device test is still
  zero, build unsigned (SmartScreen may warn), and the
  owed list below is real. The number is seeded-scene
  parity, not "0.4.1 fully ported".

## Per-surface Δ8 (light / dark, surface mean, behind)

| surface | light | dark | mean | behind |
| --- | ---: | ---: | ---: | ---: |
| sidebar | 96.44 | 96.32 | 96.38 | 3.62 |
| composer | 96.34 | 96.22 | 96.28 | 3.72 |
| onboarding | 96.21 | 96.31 | 96.26 | 3.74 |
| schedules | 96.01 | 95.67 | 95.84 | 4.16 |
| tasks | 95.07 | 94.97 | 95.02 | 4.98 |
| settings-accounts | 94.93 | 94.88 | 94.91 | 5.09 |
| settings-appearance | 94.58 | 94.49 | 94.53 | 5.47 |
| machines | 94.72 | 94.04 | 94.38 | 5.62 |
| requests | 94.13 | 93.85 | 93.99 | 6.01 |
| settings-general | 93.65 | 93.56 | 93.60 | 6.40 |
| transcript | 92.91 | 92.70 | 92.81 | 7.19 |
| palette | 92.36 | 93.18 | 92.77 | 7.23 |
| picker | 92.78 | 92.31 | 92.54 | 7.46 |
| terminal | 92.04 | 92.22 | 92.13 | 7.87 |
| settings-agents | 93.74 | 90.48 | 92.11 | 7.89 |
| find | 92.01 | 91.96 | 91.99 | 8.01 |
| projects | 91.76 | 91.82 | 91.79 | 8.21 |
| dock (7 tabs) | — | — | 90.14 | 9.86 |

Dock tabs (light / dark, tab mean): files 91.86/92.10
(91.98), previews 91.22/91.45 (91.34), notes 91.04/91.13
(91.09), pulls 90.52/90.63 (90.58), editor 89.57/89.66
(89.61), changes 89.28/89.40 (89.34), history 87.66/86.47
(87.07, worst frame in the set).

Eye check (transcript light, dock-history dark): framing,
edited-files cards, registry file marks (orange Rust mark
on `.rs`/`Cargo.lock`), dock history list all read v1-like.
Remaining tells are the known ones: saturated glyph-pack
icon colours vs the ref's muted glyphs, settings-agents
dark gap (coloured nav icons + drawn raster agent marks).

## Deliverables (from CI 51284161426 `koko-windows`)

- `~/workspace/koko-rune-windows-single.zip` — 52,562,571
  bytes, sha256
  `58828ae2db42eb2d19fab7289a8c26a0998e1cdff5e3a2e5c373891e00c75b4b`,
  contains exactly `koko-rune.exe` (132,640,256 bytes,
  kokod 12f9ba8 embedded). Double-click, own data/port/
  token, v1 untouched.
- `~/workspace/koko-rune-windows-installer.zip` —
  57,577,926 bytes, sha256
  `e37f4fc4f1da5d610ff7ac8bcbe9c965a632fcc14ed64accde919243d91e175b`,
  contains exactly `koko-rune-setup.exe` (58,112,797
  bytes, per-user Inno, no admin, silent install/uninstall
  CI-tested).
- Both zips verified locally: single entry each, `unzip -t`
  clean, no JS/TS/Python (also CI-gated). Unsigned.

## koko main moved: `dfd123f`

koko main is no longer 12f9ba8: it moved to `dfd123f`
("[docs] docs(readme): bring the docs up to date with Koko
0.4.2"), 19 commits / 59 files ahead of 12f9ba8. The
12f9ba8 → 081d21c (0.4.2) delta is audited in
`docs/v1-081d21c-delta.md` (zero `crates/` and zero
`packages/koko-client` changes, no RPC change; palette
ranking 9d88482 already ported in `docs/palette-042.md`);
081d21c → dfd123f is 2 docs-only commits (README/guides/
screenshots), no code. So this report's pin is one release
behind latest main, but nothing in the move changes the
daemon or invalidates these refs — the next pin bump is a
refs re-capture + the owed 0.4.2 items below, not a
re-architecture. (koko-rune origin/main also moved past
371ef7e while this measured — lane-b/lane-c/refs merges;
numbers above are exact for 371ef7e only, and the zips
above are the 371ef7e build.)

## Owed list

Parity iteration, worst first: dock history (87.07) and
the dock tab set generally (90.14), projects (91.79),
find (91.99), settings-agents dark (90.48; coloured nav
icons, drawn opencode/omp/antigravity marks), terminal
(92.13), picker (92.54), palette light (92.36). Glyph-pack
colour muting is the cross-surface tell.

From the 12f9ba8 delta (`docs/v1-12f9ba8-delta.md`), still
owed after this merge set (icon registry, Activity
markers, Tools sheets, latest-turn indicators and live
work naming landed): accessibility speak search/find
counts (414e30e, needs Rune announcement API check),
right-click edit menu on raw/secret fields (948c8db,
masked fields never cut/copy), terminal exact Cmd chords
at pane hookup (2ca12ce), markdown Properties fold
(429202e, no front-matter surface yet), quote whole-
character cap, machines phase-timer verification.
Pin/Unpin tooltip waits on hover pin/archive actions.

Lane-owed, named in their docs: transcript live surface
(`Working for {elapsed}` + orbit loader, silence notice +
Stop/interrupt, settled run-summary phrases, work
hierarchy, rest of toolActivity); settings added-agents
section, harness-update records, Cursor SDK action,
pairing status/approval follow-up, onboarding external
links, expiry timezone conversion, Tools args textarea /
masked secret inputs / Escape-to-close; palette
newest-first ordering within tiers (needs `updated_at` in
the UI thread model), Notes/themes palette groups.
Pair/tools scenes exist (`settings-pair{,-dark}`,
`settings-tools{,-dark}`, `settings-tools-sheet`) but
have no v1 refs and are not in the CI snap set — unmeasured.

From 0.4.2 (`docs/v1-081d21c-delta.md`): ordered-list
parsing + wider list indent (3f2a802, the one snap-moving
item), inline-code double-click selection (b17de2c, gated
on Rune selection API), forge mention guards with the
PR-body surface (8f56a1c).

Release owed: Grope's Windows device test, code signing
(his cert decision), signed APK/mobile later.
