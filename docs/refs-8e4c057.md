# v1 reference captures at `8e4c057` (v0.4.0)

Pin bump `b482d8f` (v0.3.2) → `8e4c057e07a7ae309201960f01e203c30782d128`
(v0.4.0), plan + audits: `docs/v1-8e4c057-refs-plan.md`,
`docs/v1-8e4c057-rpc-delta.md`, `docs/v1-8e4c057-desktop-delta.md`.
Same seeded scenes/profiles as the b482d8f captures (seed bumped to
0.4.0, `supports_fork`/`brief_in_all_threads`/`prewarm_first_turn:
false`, `daemon.info.features: []`, composer choices `group: null`);
scene/seed definitions stay in the `docs/refs-*-b482d8f.md` set.
Old `reference-b482d8f/` dirs stay until the new gate is accepted,
then delete in a separate commit. Every Δ8 number resets; judging
bars must be re-derived by eye, not carried over.

## Capture runs (2026-12-23, branch `feat/refs-8e4c057`)

Push-triggered (paths `tools/refs/**` + `xtask/**`), not dispatched.

| workflow | run | result |
| --- | --- | --- |
| refs-r4 | 51247685456 | success, addon built (cache miss) |
| refs-r5 | 51247685355 | success, addon built (cache miss) |
| refs-sidebar | 51249128217 | success, stamp-matched cache |
| refs-r2 | 51249128203 | success, stamp-matched cache |
| refs-dock | 51249128286 | success, stamp-matched cache |

48 PNGs + 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-8e4c057/`,
all `v1_rev` = the full 8e4c057 sha, 1280×820, no debug PNGs.

Renderer proof: r4/r5 logs show `Cache not found for input keys:
refs-addon-8e4c057-v1` then `refs: building fork addon for FORK
commit 4138fba0de96796ce64aa4e25636446e0297e373`. Sidebar/r2/dock
first failed before checkout (workspace xtask build resolving the
app's git `rune` dep, unfetchable in refs CI; fixed by building
xtask standalone like r4/r5), then hit the new cache key and logged
`fork addon stamp matches FORK commit 4138fba0…` — the addon the
r4/r5 runs built from this pin's FORK, not the b482d8f renderer.
Duplicate r4/r5 re-runs from the fix push were cancelled; their
filed artifacts are from the first runs (capture code unchanged).

New boot RPCs answered generically by the fakedaemon, no crash:
`cursor.status`, `helper_models.health`, `picker.refusals`,
`outbox.list`, `machines.info`. No WhatsNew/update dialog, no
error toast in any scene.

## Visual notes (eye-checked, light + dark samples per surface)

- Lime is the dark accent now: on-toggle, palette focus ring,
  requests `Run once` row + `1 of 3`, machines `Get Tailscale` /
  `Turn on Koko network`, dock Changes `Thread` segment. Light
  stays warm beige; picker `Low` reads green, selected provider
  row pale blue, `Default` tag on GPT-6.1-Sol.
- Shell furniture moved: `Hand off` top-right, `Resume session`
  under New chat, composer placeholder `Type / for commands`,
  permission chip `Ask`, thread tab strip in dock scenes.
- Settings nav is much longer (Notifications, Keyboard,
  Integrations, Tools, Skills, Plugins, Projects, Paired devices,
  Background activity, Storage, About); Appearance has
  Light/Dark/System cards + per-theme Window/Advanced rows;
  General gained worktree fetch/archive rows.
- Projects add-menu: `Repository…` / `Group of repositories…`.
  Palette Suggested leads with `Resume session`, then New thread /
  Toggle right sidebar / Split right / Go back / Settle / Snooze /
  Mark unread. Onboarding hero: "Start another task while your
  agent works." Tasks page grouped Running/Needs review/To do/
  Inbox/Done with keyboard hints. Dock Changes gained Push row +
  Thread/Turn/Uncommitted/Staged/Branch/Commit segments; PRs &
  issues gained Open/Closed/All + Sort + search.
- Dock scenes keep the titlebar thread tooltip in frame (same
  capture artifact as b482d8f). Everything else clean: seeded
  content per scene, no menu/intro leftovers.

## Re-measure 2026-12-23 (main 81577f9, CI 51262511421 snaps)

Δ8 vs reference-8e4c057, 48 frames: **18-surface mean 93.32**
(dock tabs one surface), per-image 92.55. Sidebar 96.38,
composer 96.28, onboarding 96.26, schedules 95.84, tasks 95.02,
accounts 94.91, machines 94.38, appearance 94.53, requests
93.99, general 93.61, palette 92.72, picker 92.55, find 92.34,
terminal 92.25, projects 92.11, dock 90.27 (history 87.19 worst
tab), transcript 89.06, settings-agents 87.21. Transcript drop
is scene scroll framing (ref rich-bottom shows edited-files
cards, Rune snap earlier turns); agents drop is seed shape
(ref 8 installed, no switches; Rune 5 + switches + catalog grid)
plus segmented selected not lime. Below 93.5 gate vs latest
main; parity iteration owed. Bundled kokod pin 8e4c057,
check-bundle green in CI, unsigned.

## Lane B worst-surface redo (2026-12-23, feat/lane-b-worst)

Transcript tail reframed to rich-bottom (previous edited-files
card rows 1..4 + footer, last turn whole with its card;
dividers, dim directory, muted footer/card glyphs) and
settings-agents reshaped to the fakedaemon seed (8 installed
agents, no version/path, no switches until the settings doc
lands, empty registry under "More agents", accent segmented
thumb, mark-shaped agent tiles, 65px row pitch). Chrome,
sidebar and settings-nav glyphs paint muted ink in outline
form like the refs (`Tokens::pack` is muted ink except the
selection fill).

Δ8 whole-frame vs reference-8e4c057 (CI snaps identical to
local CpuPainter, deterministic): transcript 92.72/92.97
(was 89.06), settings-agents 94.71/94.95 (was 87.21),
sidebar 96.49/96.36, palette 91.91/93.48, dock-changes
89.31/89.42, settings-general 93.68/93.58. After merging
origin/main (transcript-041/settings-041/delta-041 lanes:
real provider/file marks, kit segmented alpha) and keeping
the muted glyphs + card trailing icons + dim directory:
transcript 93.81/93.15, settings-agents 95.45/95.17,
palette 91.93/93.48, dock-changes 89.59/89.47, sidebar and
settings-general unchanged. Judged visually side-by-side:
framing, cards, segmented and rows match the refs; the
remaining transcript Δ8 is mostly text AA (LCD fringe in
refs vs grayscale hinted, docs/text-aa.md ceiling) plus
sidebar glyph-shape detail. 95 reached on settings-agents,
not on transcript.
