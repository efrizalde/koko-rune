# v1 R5 reference captures at `b482d8f`

Rest/projects reference snaps for R5, captured from v1
`efrizalde/koko` `b482d8f493096d9081b78b3f6c6bad2edab4e5f8`
(v0.3.2) via the `refs-r5` CI workflow (local capture
blocked on this machine: no v1 fork addon / pnpm, same as
R4). PNGs land in `parity/r5/reference-b482d8f/` from a
reviewed artifact, with `manifest.json` (rev, seed, sizes).

## Surfaces

| Scene | v1 surface / route |
| --- | --- |
| projects | Sidebar add-project menu (`sidebar/rows.tsx` AddProjectButton) |
| palette | Sidebar search → command palette (`nav/Palette.tsx`) |
| find | Ctrl+F find in thread, query `compare-and-swap` (`find/FindBar.tsx`) |
| terminal | Dock toggle → empty-dock Terminal chip (`terminal/Terminal.tsx`) |
| tasks | Rail Tasks page, seeded rows (`tasks/TasksPage.tsx`) |
| machines | Settings > Machines tab (`settings/Machines.tsx`; v1 has no standalone machines page) |
| onboarding | Welcome hero, `KOKO_ONBOARDING=1` launch (`onboarding/Welcome.tsx`) |

Each scene names the Rune `--snap` scene it judges
(`projects`, `palette`, `find`, `terminal`, `tasks`,
`machines`, `onboarding`, each `-dark`).

## Seed

Fakedaemon `r5` profile (`xtask/src/seed_r5.rs`): the full
thread set with "Transcript parity fixture" (tid 13)
selected, the six `Rest::seed_scene` tasks via
`tasks.items.list` (ALP-14 running … ALP-11 done, same
keys/titles/statuses/priorities/projects, `updated_at`
carrying the scene's relative labels), two
`threads.find` hits for `compare-and-swap`, and one seeded
terminal whose `terminals.subscribe` replays the scene's
six lines as a `terminal.output` notification (v1 paints
the terminal from that notification, not the result).
Machines reads the existing `network.status` seed
(disabled, no machines).

## Harness

- `tools/refs/capture-v1-r5.sh [out-root]` — R4 harness
  pattern: v1 checkout at the pinned rev, pnpm install,
  fork GPUIX addon, seeded daemon (`r5` profile), Xvfb
  capture, PNG IHDR + RPC verification (threads.find,
  tasks.items.list, terminals.list, terminals.subscribe
  must appear in the fakedaemon log), manifest via
  `xtask manifest-r5`.
- `tools/refs/capture-r5.ts` — one launch per theme for
  projects → palette → find → terminal → tasks → machines
  via the real user route, plus a second launch per theme
  with `KOKO_ONBOARDING=1` for the hero. Probes are v1
  testids. Pointer parked on the titlebar (corner for
  onboarding: its dot grid lights around the pointer);
  Machines intro dismissed before probes.
- `.github/workflows/refs-r5.yml` — `ubuntu-22.04`, manual +
  harness changes on `feat/r5-parity` only, uploads
  `r5-refs-b482d8f`.

## Visual judging bar

By eye at native 1280x820 before filing: projects shows
the two-row add menu over the seeded sidebar; palette
shows Suggested/Threads/Tasks/Projects groups; find shows
the bar with two results; terminal shows the six seeded
lines; tasks shows the six seeded rows grouped by status;
machines shows the network-off settings pane; onboarding
shows the hero headline + CTA with no lit-grid blob at the
pointer. No intro/toast/hover leftovers. Judge Rune snaps
side by side with `cargo run -p xtask -- side-by-side`;
Δ8/255 alone is not a pass.
