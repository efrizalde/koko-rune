# v1 R4 reference captures at `b482d8f`

Settings/requests/schedules reference snaps for R4, captured
from v1 `efrizalde/koko`
`b482d8f493096d9081b78b3f6c6bad2edab4e5f8` (v0.3.2) via the
`refs-r4` CI workflow (local capture blocked on this machine:
no Vulkan ICD / `libxkbcommon-x11`, docs/refs-b482d8f.md).
PNGs land in `parity/r4/reference-b482d8f/` from a reviewed
artifact, with `manifest.json` (rev, seed, file sizes).

## Surfaces

| Scene | v1 surface |
| --- | --- |
| settings-general | Settings > General (`settings/primary.tsx`) |
| settings-appearance | Settings > Appearance (`settings/Appearance.tsx`) |
| settings-agents | Settings > Agent providers (`settings/primary.tsx`) |
| settings-accounts | Settings > Accounts (`settings/secondary.tsx`) |
| requests | Front pending approval over the composer (`transcript/Requests.tsx`, `requests/ApprovalCard.tsx`) |
| schedules | Schedules rail page, seeded list, none open (`schedules/SchedulesSidebar.tsx` + `SchedulesPage.tsx`) |

v1 paints only the front pending approval — there is no
queue stack or `1 of N` badge in the tray. Schedules is a
rail page: list in the sidebar's place, "Choose a schedule"
empty page with starter templates beside it.

## Seed

Fakedaemon `r4` profile (`xtask/src/seed_r4.rs`): the
sidebar thread set (no fixture threads, so the sidebar
matches the Rune seed), "Fix the flaky checkout test"
(tid 1) selected with three pending approvals (Bash command
with a session rule, Edit with acceptEdits, AskUserQuestion)
and three schedules on Alpha Service (Morning triage
weekdays 9:00 enabled, Dependency sweep Mondays 10:00
enabled, Release notes draft Fridays 16:00 paused).
Settings values are the existing `settings.get` seed;
providers/accounts are the existing seeded catalogs.

## Harness

- `tools/refs/capture-v1-r4.sh [out-root]` — dock harness
  pattern: v1 checkout at the pinned rev, pnpm install,
  fork GPUIX addon, seeded daemon (`r4` profile), Xvfb
  capture, PNG IHDR + RPC verification (threads.get,
  settings.get, providers.list, schedules.list must appear
  in the fakedaemon log), manifest.
- `tools/refs/capture-r4.ts` — one launch per theme; scenes
  in sequence via the real user route (thread, rail
  schedules, rail settings, settings tabs). Probes are v1
  testids. Pointer parked on the titlebar so no hover paint
  is filed; Machines intro dismissed before probes.
- `.github/workflows/refs-r4.yml` — `ubuntu-22.04`, manual +
  harness changes on `feat/r4-refs` only, uploads
  `r4-refs-b482d8f`.

## Visual judging bar

By eye at native 1280x820 before filing: requests shows one
approval card ("Run this command?", command well, Run once /
session / Decline rows) over the composer; schedules shows
the three seeded rows + Suggested templates and the
choose-a-schedule page; each settings pane shows its real
heading, sections and controls with no problem line; no
intro/toast/menu/hover leftovers. Judge Rune snaps side by
side with `cargo run -p xtask -- side-by-side`; Δ8/255
alone is not a pass.
