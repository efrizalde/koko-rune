# Final report: koko-rune vs koko main — 2026-12-24

Deadline measure (14:41 WIB). Pin chase: koko main
moved three times during the chase —
`49fe014` (0.4.3) -> `d80a6a2` (72 commits) ->
`4f45f35b6b44cab0ce3e64782cbf95632a47c874` (5 more)
-> current main
`5c889523ed4f3dfa008d4b44fd1492c7cb88a2c1`
(0.4.4, merge PR #1712, 2026-12-24T06:33:23Z,
verified by `git ls-remote` + GitHub API at
measure time). Total 85 commits / 236 files past
49fe014.

Refs re-captured at 4f45f35 (all five refs
workflows green: sidebar 51526832738, r2
51526832687, r4 51526832655, dock 51526832591,
r5 51526832661) and filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-4f45f35/`
(48 frames). Bundled kokod pin + capture harness
bumped to 4f45f35 in the same lane
(`docs/refs-4f45f35.md`, `docs/v1-d80a6a2-delta.md`,
`docs/v1-4f45f35-delta.md`).

The remaining 4f45f35 -> 5c88952 delta (8 commits,
10 files) is audited: mobile find sent-message
jump list (apps/mobile only) + 0.4.4 version bump
(Cargo.toml/lock, app.json, package.json) +
CHANGELOG/releaseHistory.json entries. No desktop
seeded surface changes; the only desktop-visible
item is the 0.4.4 version string / release-history
entry, which no seeded frame shows. So the mean
below, measured vs the 4f45f35 refs, is the exact
seeded-frame mean vs current main 5c88952 for
these 48 frames — but the pin bump (refs, bundled
kokod, harness) to 5c88952 is still owed before
any number is labelled "vs 5c88952 refs", and the
mobile find list + 0.4.4 strings are unported.

## Exact mean

Measured build `272928f` (feat/refs-d80a6a2:
d80a6a2 delta small ports + 4f45f35 pin), CI
51526832636 linux green, snaps artifact 69 PNGs;
tracked `parity/*.png` byte-identical to the
artifact (seeded scenes unchanged by the delta
ports). `xtask compare` Δ8 whole-frame 1280x820,
48 frames, per-frame 2dp:

- **18-surface mean 95.9803% — 4.0197 behind**
- **per-image mean 95.5127% — 4.4873 behind**

(vs 49fe014 refs the same build lineage measured
95.9833 / 95.5171 — the new refs barely move the
seeded frames.) Literal 100.00% is not reachable:
residual is text AA/LCD fringe + brand glyphs vs
v1. Do not promise it, do not inflate.

Per-surface (light/dark, mean): composer
97.51/97.39 (97.45), sidebar 97.51/97.38 (97.45),
settings-agents 97.09/96.90 (97.00), tasks
97.03/96.88 (96.96), settings-accounts
96.89/96.83 (96.86), schedules 96.87/96.64
(96.76), onboarding 96.68/96.39 (96.54), machines
96.48/96.36 (96.42), requests 96.28/96.12
(96.20), settings-appearance 96.09/95.94 (96.02),
palette 95.84/95.52 (95.68), settings-general
95.53/95.39 (95.46), picker 95.43/95.26 (95.35),
transcript 95.24/95.05 (95.15), projects
94.92/94.75 (94.84), find 94.85/94.65 (94.75),
terminal 94.80/94.58 (94.69), dock 94.11 (7 tabs:
files 95.08/94.81, notes 94.83/94.57, previews
94.40/94.17, pulls 94.26/94.04, changes
94.19/93.86, history 93.79/93.49, editor
93.20/92.85 worst).

Eye-checked sidebar-selected light and dock-editor
dark side-by-side vs the 4f45f35 refs: v1-like,
no clipping or breakage; dock editor/history text
AA remains the tell.

## Windows deliverables

Refreshed from the `272928f` windows artifact
(CI 51526832636) once the windows job completes;
sizes/sha256 recorded in `docs/handoff-opus.md`.
Until then the zips on disk are the round-13
`9a5be28` build (bundled kokod 49fe014). Either
way: double-click single exe / per-user installer,
own KokoRune data/port/token, v1 `~/.koko` never
read, unsigned (SmartScreen may warn), Grope's
Windows device test still zero — **not
release-ready**, no such claim without that test.

## Owed, in order

1. Pin bump 4f45f35 -> 5c88952 (refs, bundled
   kokod, harness together), port mobile-find
   sent list + 0.4.4 version/release-history
   strings, re-measure, zip refresh from that
   main's green CI. Keep chasing main as it moves.
2. Parity worst-first: dock editor/history,
   terminal, find, projects, transcript (text AA).
3. Owed features in `docs/handoff-opus.md`.
4. Grope device test, code signing (his cert
   decision), signed APK/mobile later.

## Round 15 deliver (2026-12-24)

Windows zips refreshed from the first green CI at
>= `0238e8f` on main: CI run 51531002868, head
`0238e8fc4f2632e62b19ec1fbcd404fcd3ec7255`,
linux + windows both success (main had not
advanced past 0238e8f when checked after green).
Downloaded the run's `koko-windows` artifact,
verified, and copied byte-identical to:

- `~/workspace/koko-rune-windows-single.zip`
  53,922,442 B, sha256
  `9e8ccb096c9982f789e9eeaf788ba10b6d29c2a9539add5c33b8fbd6dee7c78b`
  — single entry `koko-rune.exe`
  (136,840,192 B), `unzip -t` clean.
- `~/workspace/koko-rune-windows-installer.zip`
  58,544,869 B, sha256
  `201a55ed6b459b6b5fed1c21e0666e0fd2371b2dbcf390c2f3cd47125b0ce871`
  — single entry `koko-rune-setup.exe`
  (59,079,453 B), `unzip -t` clean.

No JS/TS/Python in either zip (exe only).
Bundled kokod in this build: pin
`4f45f35b6b44cab0ce3e64782cbf95632a47c874`
(`.github/workflows/ci.yml` at 0238e8f) — this
supersedes the stale 49fe014 bundled kokod in
the previous on-disk zips (9a394c9 / CI
51522429421). Koko main at deliver time:
`5c889523ed4f3dfa008d4b44fd1492c7cb88a2c1`
(0.4.4), i.e. 8 commits past the 4f45f35 pin;
pin bump to 5c88952 still owed (separate lane),
so nothing here is labelled vs 5c88952 refs.
Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
