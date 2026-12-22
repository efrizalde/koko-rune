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
Machines reads the `network.status` seed (disabled, self
member only, no Tailscale). Projects needs `KOKO_GROUPS=1`
(group menu gates on daemon >= 0.15.0; the seed reports the
v1 app version) and a seeded `projects.browse` listing.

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

## Capture + Δ8 (2026-12-22)

Captured in CI run 51157856900 (after three probe/seed
fixes: group-menu gate, terminal-screen probe,
network.status shape), reviewed by eye, filed in
`parity/r5/reference-b482d8f/` with manifest. Whole-frame
Δ8/255 vs the Rune seeded scenes (`xtask compare`):

| Scene | light | dark |
| --- | ---: | ---: |
| projects | 91.81 | 92.05 |
| palette | 92.04 | 93.15 |
| find | 91.21 | 91.38 |
| onboarding | 92.85 | 92.88 |
| machines | 64.48 | 64.75 |
| terminal | 91.91 | 91.98 |
| tasks | 94.84 | 94.76 |

Visual judgement: tasks/terminal/onboarding are v1-like
side by side. Palette was a real gap at capture (20.53/
22.21: pale backdrop, different Suggested rows, ⌘ chips);
the palette parity lane (feat/palette-parity) closed it —
dark scrim, panel at top 156, no All-machines pill or
close X, Ctrl caps, v1 Suggested order with the green
"Resume session" outline, Transcript-fixture background —
to 91.85/92.92, v1-like side by side (single-colour row
glyphs vs v1's multicolour ones are the main tell).
Machines is structurally mismatched: v1 is Settings >
Machines network-off (Tailscale-missing card + turn-on),
the Rune scene paints its own machines page. Find/projects
sat in the high 80s at capture; the find/projects parity
lane (feat/find-projects-parity) closed them to
91.21/91.38 and 91.52/91.53 — both scenes now seed the
Transcript-fixture background (Palette slice framing:
previous edited-card rows 1..4, then the last turn), the
add-project menu anchors at the sidebar button (276,202)
with the open-state button fill, and the find scene seeds
the same two `threads.find` hits the r5 fakedaemon serves
v1 (dated Dec 9, 2026) instead of folding the transcript
(three undated local matches); find bar gains the v1
clear-query disc, blue chevrons, pink close disc, wider
date fields and taller result rows. Judged v1-like side
by side; remaining tells are single-colour glyphs and
text AA in the sidebar/transcript, which cap both
surfaces near 91.5. The shared edited-card geometry
(45px rows, 54 header, ring file glyph) also lifted
palette to 92.04/93.15 and dock-changes 89.75 -> 89.86,
transcript rich-bottom unchanged at 91.56. Machines is
the top rest cause.

Rest parity lane 2 (feat/parity-rest2, off main b2ca2d2;
baseline re-snapped there, committed PNGs were stale):
onboarding 92.85/92.88 -> 96.18/96.29 (hero anchors from
the ref: mark y184, headline 76px pitch 79 tracking -2.2
breaking after "task", near-invisible dot grid, blue-disc
CTA arrow, Press row pinned bottom 28); terminal
91.96/92.08 -> 92.26/92.35 (v1 panel chrome "Terminal" +
alive dot instead of the zsh tab strip, mono pitch 21,
inline prompt input with no Run bar, edited-card dock
background, icon-cluster titlebar); palette 92.07/93.21
-> 92.07/93.36 (dark scrim 0.67; light stays 0.61 — the
v1 light scrim is a gradient and a flat 0.67 crosses the
Δ8 cliff frame-wide); find 91.45/91.70 -> 91.54/91.81
(pale clear disc, v1 12/16 snippet + 11 role sizes,
fainter date placeholders). All four judged v1-like side
by side; remaining tells are the shared sidebar/
transcript glyphs and AA, owned by other lanes.

The projects2 lane then painted the
v1 filled folder mark (yellow front, orange back tab,
dark outline) in the add menu, search rows, card headers
and the add button, the blue open-state button fill
(#ced9de/#23374a) and the 28px card header band, lifting
projects to 91.81/92.05, v1-like side by side; sidebar-
selected unchanged at 96.39. Remaining tells are the
multicolour coordinator/new-thread glyphs and subpixel
text AA vs Rune grayscale, which cap the surface.
