# Report: koko-rune `2537f3c` vs v1 refs `62b5248` (0.4.2)

Round-2 pin+measure lane, 2026-12-23. Pin chase first:
koko main is still `dfd123faff3396cf159d6f8f2823be26d35c2f52`
(2026-12-23T08:11:57Z, docs-only) — `dfd123f...main` compare
is identical, zero commits past it, so no code moved and
nothing to bump: refs stay `reference-62b5248/`, bundled
kokod pin stays `62b52489c48d3662eae1000b52d964bf8acfbd4e`
(`src/bundle.rs`, CI checkout, `docs/bundled-kokod.md`
unchanged). Latest code main remains 62b5248; dfd123f is
docs-only on top of it (see `docs/refs-62b5248.md`).

Measured: merged koko-rune main `2537f3c` (lane-b worst-
surface + lane-c features + lane-d device-ready merges on
top of the `371ef7e` report), CI run 51297132869 green
linux+windows (fmt/clippy/test, headless snaps, bundled
kokod at 62b5248, exe+installer, bundled-daemon smoke,
silent install/uninstall), unsigned. Snaps from that run's
`snaps` artifact (69 PNGs) copied to `parity/*.png`
(60 tracked files changed; dialog/onboarding-agents/
settings-devices/tasks-board snaps are gitignored `*.png`
and stay on disk only, as before).

Δ8 = % pixels within 8/255 per RGB channel, whole frame
1280×820, same definition as `xtask compare` (spot-checked
with the xtask binary: transcript-light 93.80,
dock-history-dark 89.61, settings-agents-dark 95.17 — all
match). All 48 reference frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-62b5248/`
measured; dock's 7 tabs count as one surface, so 18 surfaces.

## Headline

- **18-surface mean 94.07%** (unrounded 94.0729) — **5.93%
  behind** (100 − mean). Up from 93.75 on the 12f9ba8 refs
  at `371ef7e` (`docs/report-12f9ba8.md`) and 93.32 on these
  62b5248 refs at the pin bump (`docs/refs-62b5248.md`).
  Biggest movers since then: settings-agents 87.21 → 95.31,
  transcript 89.07 → 93.47, dock 90.26 → 90.90
  (history-dark 86.59 → 89.61).
- **Per-image mean 93.28%** (unrounded 93.2803, 48 frames)
  — 6.72% behind. Lower than the surface mean because dock
  (14 frames, worst surface) weights fully here.
- Not release-ready: Grope's Windows device test is still
  zero, build unsigned (SmartScreen may warn), and the owed
  list below is real. The number is seeded-scene parity,
  not "0.4.2 fully ported".

## Per-surface Δ8 (light / dark, surface mean, behind)

| surface | light | dark | mean | behind |
| --- | ---: | ---: | ---: | ---: |
| sidebar | 96.46 | 96.33 | 96.39 | 3.61 |
| composer | 96.37 | 96.25 | 96.31 | 3.69 |
| onboarding | 96.21 | 96.31 | 96.26 | 3.74 |
| schedules | 96.02 | 95.69 | 95.85 | 4.15 |
| settings-agents | 95.45 | 95.17 | 95.31 | 4.69 |
| tasks | 95.09 | 94.99 | 95.04 | 4.96 |
| settings-accounts | 94.96 | 94.91 | 94.93 | 5.07 |
| settings-appearance | 94.61 | 94.52 | 94.56 | 5.44 |
| machines | 94.75 | 94.06 | 94.41 | 5.59 |
| requests | 94.14 | 93.86 | 94.00 | 6.00 |
| settings-general | 93.68 | 93.58 | 93.63 | 6.37 |
| transcript | 93.80 | 93.14 | 93.47 | 6.53 |
| palette | 91.91 | 93.46 | 92.68 | 7.32 |
| picker | 92.81 | 92.34 | 92.57 | 7.43 |
| find | 92.64 | 92.20 | 92.42 | 7.58 |
| terminal | 92.37 | 92.31 | 92.34 | 7.66 |
| projects | 92.35 | 92.09 | 92.22 | 7.78 |
| dock (7 tabs) | — | — | 90.90 | 9.10 |

Dock tabs (light / dark, tab mean): files 92.19/92.18
(92.18), previews 91.54/91.53 (91.54), notes 91.37/91.21
(91.29), changes 91.05/90.88 (90.97), pulls 90.85/90.71
(90.78), editor 89.89/89.74 (89.82), history 89.88/89.61
(89.74, worst tab; history-dark is the worst frame in the
set).

Eye check (transcript light, dock-history dark): framing,
edited-files cards, registry file marks, dock history list
with staged subline all read v1-like; no layout breakage.
Remaining tells are the known ones: saturated glyph-pack
icon colours vs the ref's muted glyphs, palette-light gap.

## Deliverables (from CI 51297132869 `koko-windows`)

- `~/workspace/koko-rune-windows-single.zip` — 52,643,017
  bytes, sha256
  `2d528a230da2a824eb5b636762ab9c7bfbc57a76089723f20738da588455055d`,
  contains exactly `koko-rune.exe` (132,913,152 bytes,
  kokod 62b5248 embedded). Double-click, own data/port/
  token, v1 untouched.
- `~/workspace/koko-rune-windows-installer.zip` —
  57,594,334 bytes, sha256
  `ff3a1b137f42697232bcb21119b1f4489c6ba3ddae7d3830d27d466a293eb03c`,
  contains exactly `koko-rune-setup.exe` (58,129,616
  bytes, per-user Inno, no admin, silent install/uninstall
  CI-tested).
- Both zips verified locally: single entry each, `unzip -t`
  clean, no JS/TS/Python (also CI-gated). Unsigned.

## Owed list

Parity iteration, worst first: dock history/editor tabs and
the dock set generally (90.90), projects (92.22), terminal
(92.34), find (92.42), picker (92.57), palette light
(91.91). Glyph-pack colour muting is the cross-surface tell.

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
Escape-to-close; palette newest-first ordering within tiers
(needs `updated_at` in the UI thread model), Notes/themes
palette groups. Pair/tools scenes have no v1 refs and are
not in the CI snap set — unmeasured. From 0.4.2
(`docs/v1-081d21c-delta.md`): ordered-list parsing + wider
list indent (3f2a802), inline-code double-click selection
(b17de2c, gated on Rune selection API), forge mention
guards with the PR-body surface (8f56a1c).

Release owed: Grope's Windows device test, code signing
(his cert decision), signed APK/mobile later.
