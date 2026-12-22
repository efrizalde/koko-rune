# v1 sidebar reference re-capture at `b482d8f`

Lane A refs for R1. Decision (audit §7.1 option a): re-capture
the seeded sidebar reference from v1 `efrizalde/koko`
`b482d8f493096d9081b78b3f6c6bad2edab4e5f8` (v0.3.2) instead of
gating against the pre-`b482d8f` PNGs in
`koko-v2/parity/sidebar/reference/` (Create-coordinator rows,
old Projects header, no mark-all-read slot — audit §0.1).
Landed 2026-12-22: `parity/sidebar/reference-b482d8f/
selected-{light,dark}-1280x820.png` + `manifest.json`, from
CI run 51044613614, visually inspected clean (seeded state
exact, no intro dialog/toast/hover, Solid light+dark).
Scores against the old refs stay informational, never the
R1 gate number; gate against these.

## Harness

- `tools/refs/capture-v1-sidebar.sh [out-dir]` — clones v1,
  checks out the pinned rev, `pnpm install --frozen-lockfile`,
  builds Koko's GPUIX **fork** addon (`apps/gpuix/native/
  update.sh`, `KOKO_NATIVE_CHECKS=0`; the npm
  `@gpuix/native@0.11.0` prebuilt is not the reference
  renderer), starts the seeded daemon, captures under Xvfb,
  verifies seeded state was reached (`threads.list` +
  `threads.get` in the fakedaemon log, PNG IHDR = 1280×820),
  writes `manifest.json`.
- `tools/refs/capture-sidebar.ts` — automation driver,
  copied into the v1 tree by the shell script (module
  resolution). Pins: `KOKO_APPEARANCE=light|dark`,
  `KOKO_OPAQUE=1`, `KOKO_WINDOW_MATERIAL=solid`,
  `KOKO_REDUCED_MOTION=1`, `KOKO_WINDOW_SIZE=1280x820`,
  `GPUIX_BACKGROUND=1`, fresh scratch data/client/credentials
  dirs per theme, selection by clicking
  `thread-01a2583e-0000-7000-8000-000000000001`
  ("Fix the flaky checkout test"), pointer parked at
  (1200,700) so no hover paint is captured. Fails if the
  seeded projects/selection never appear — a connecting or
  onboarding frame is never filed as a reference.
- `xtask` `fakedaemon` (Rust, ported from the old
  `fakedaemon.py`, itself copied from
  `koko-v2/scripts/parity/fakedaemon.py`), `sidebar` profile:
  Alpha/Beta/Gamma, 8 project threads + 2 recents, archived
  `{alpha: 1}`, failed Beta thread (red bell dot), fixed ids,
  2026-12-09 timestamps (audit §7.2). Same seed the Rune
  `sidebar-selected{,-dark}` scenes bake in.
- `.github/workflows/refs-b482d8f.yml` — runs the harness on
  `ubuntu-22.04` (v1's proven Xvfb + Mesa lavapipe capture
  image, `gpuix-platforms.yml` in v1) and uploads
  `selected-{light,dark}-1280x820.png` + logs as an artifact.
  PNGs are committed to `parity/sidebar/reference-b482d8f/`
  from a reviewed artifact, not straight from CI.
- Xvfb must run `-screen 0 1440x900x24 -extension Composite`:
  without it Xvfb offers a 32-bit visual, GPUI's window is
  redirected off-screen, and captures come out black (v1 CI
  comment, same flag).

## Local blocker (this machine, 2026-12-22)

Headless capture was attempted locally first and is blocked
here, exactly:

1. No Vulkan ICD: `/usr/share/vulkan/icd.d/` does not exist
   (no Mesa lavapipe), so GPUI/wgpu has no device under Xvfb.
2. `libxkbcommon-x11.so.0` missing (`ldd` on the GPUIX addon:
   `not found`).
3. Installing the packages needs approval: `apt-get update`
   approval timed out unanswered, so no system packages were
   installed and the apt route was not retried.

What did run locally: v1 cloned at `b482d8f`, `pnpm install
--frozen-lockfile` OK (pnpm 11.25.0), fakedaemon `sidebar`
profile listening, capture launched under Xvfb — the app
never connected (no RPC in the fakedaemon log, no PNG),
consistent with the addon failing to load without
`libxkbcommon-x11`. The harness preflight now fails fast
with the exact apt line instead of hanging. With approval,
the local route is that one apt line plus the script; until
then CI is the capture route.

## Reference geometry derived from v1 source at `b482d8f`

Constants verified in-tree (`apps/gpuix/src`): `TITLEBAR`
46, `RAIL` 52, frame inset 8 right/bottom, card radius 12,
sidebar default/min/max 256/208/480 (`shell/layout.ts`),
`INSET` 6, `markSlot` 16, `iconGap` 4,
`rowIndent(level) = 8 + level*20` (`sidebar/marks.tsx`),
`PROJECT_TINT` 0.04 (`sidebar/rows.tsx`). Full anatomy,
tokens and row paint: audit §1/§2/§4.

Frame at 1280×820, sidebar 256: titlebar y 0–46; rail
x 0–52, y 46–820; card x 52–1272, y 46–812; sidebar
x 52–308; content x 308–1272.

Seeded sidebar Y-stack (logical px, from the paddings in
`Sidebar.tsx:393/409`, `sidebar/rows.tsx:392` and the audit
§2.6 slot heights; frame adjustments +2 first / +4 last row
of a project group can shift a boundary by ≤4px — confirm
against the captured PNG when it lands):

| Band | y | Height |
| --- | --- | --- |
| Titlebar | 0–46 | 46 |
| Machine filter + search + bell (pad 8/4, trigger 32) | 46–90 | 44 |
| New chat + Resume session (pad 4/6, gap 2, rows 28) | 90–158 | 68 |
| Projects view row + tools (pad 10/4, row 28) | 158–200 | 42 |
| Alpha Service header (first, 28) | 200–228 | 28 |
| Investigate p99 latency (pinned) | 228–258 | 30 |
| Add retry backoff… | 258–288 | 30 |
| **Fix the flaky checkout test (selected)** | **288–318** | 30 |
| Archived (disclosure) | 318–348 | 30 |
| Beta Mobile header (40 = 12 + 28) | 348–388 | 40 |
| Turn that will fail… (failed glyph) | 388–418 | 30 |
| Offline queue for uploads | 418–448 | 30 |
| Crash on rotation… | 448–478 | 30 |
| Gamma Experiments… header | 478–518 | 40 |
| Spike: on-device summarization | 518–548 | 30 |
| Prototype the new onboarding flow | 548–578 | 30 |
| Recents header | 578–618 | 40 |
| Brainstorm names for the release | 618–648 | 30 |
| Quick question about lifetimes | 648–678 | 30 |
| End spacer | 678–684 | 6 |

Delta vs the old reference era, in one number: the Exact
harness selected this thread by clicking (180,374); at
`b482d8f` the same row's centre is ≈(180,303). The ~70px
shift is the removed Create-coordinator rows + header
changes — why the old PNG cannot gate R1.

Row X geometry: row inset 6 (rows paint x 58–302 inside the
panel), label inset 28 from row padding edge (mark slot 16
+ gap 4 + indent 8), project header padding-left 7 (border
compensation), trailing 24px tools at right 2.

## Visual judging bar

The gate is visual first, percentage second: Rune must look
like v1 side by side. A reference snap is only filed if, by
eye at native 1280×820: the full frame paints (titlebar,
rail, sidebar, content — not black, not onboarding, not a
connecting spinner); the seeded state is exact (3 projects,
selected "Fix the flaky checkout test", Archived under
Alpha, failed Beta glyph, red bell dot, Recents with 2
rows, no Create-coordinator rows, Projects/Activity header
with mark-all-read slot); no hover/menu/tooltip paint; text
is Geist, crisp, untruncated except the Gamma project name
and the long Alpha thread title; light and dark both Solid
material. Compose the judging sheet with
`cargo run -p xtask -- side-by-side` (ref left, Rune
right, light over dark) and record the visual verdict beside any Δ8/255
number — a high % with visibly wrong layout/type/icons is
not a pass, and neither is a good-looking snap of the wrong
state.
