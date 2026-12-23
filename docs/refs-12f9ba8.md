# v1 reference captures at `12f9ba8` (v0.4.1)

Pin bump `8e4c057` (v0.4.0) →
`12f9ba8323f704ee09e38d77efdf53cfebc958cb` (v0.4.1, koko main at
bump time), delta audit `docs/v1-12f9ba8-delta.md` (sibling lane).
Same seeded scenes/profiles as the 8e4c057 captures; the delta has
zero `crates/` changes, so no RPC/protocol/seed-shape change —
only the seed version strings move to 0.4.1. Snap-moving items
expected in the new refs: shared file/language icon registry
(every file row), Activity row markers, markdown Properties
fold, Tools settings rows, live work-row naming. Scene/seed
definitions stay in the `docs/refs-*-b482d8f.md` set; capture
record at 8e4c057 is `docs/refs-8e4c057.md`. Old
`reference-8e4c057/` (and `reference-b482d8f/`) dirs stay until
the new gate is accepted, then delete in a separate commit.
Every Δ8 number resets against the new refs; judging bars must
be re-derived by eye, not carried over.

Fork-addon stamp guard (all five capture scripts, landed with
the 8e4c057 bump): rebuild unless
`native/build/.refs-fork-commit` matches the `native/FORK`
commit in the v1 checkout, so a cached renderer from another
pin cannot capture these refs. Cache key
`refs-addon-12f9ba8-v1` forces a fresh addon build for this pin
regardless.

Bundled kokod pin moves in the same commit: `src/bundle.rs`
`KOKOD_PIN`, `.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`.

## Capture runs (2026-12-23, branch `feat/refs-12f9ba8`)

Push-triggered (paths `tools/refs/**` + `xtask/**`), not dispatched.

| workflow | run | result |
| --- | --- | --- |
| refs-sidebar | 51270456574 | success, addon built (cache miss) |
| refs-r2 | 51270456728 | success, addon built (cache miss) |
| refs-dock | 51270456696 | success, addon built (cache miss) |
| refs-r5 | 51270456644 | success, addon built (cache miss) |
| refs-r4 | 51270456699 | success attempt 2, stamp-matched cache |

48 PNGs + 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-12f9ba8/`,
all `v1_rev` = the full 12f9ba8 sha, 1280×820, no debug PNGs.

Renderer proof: sidebar/r2/dock/r5 logs show `Cache not found
for input keys: refs-addon-12f9ba8-v1` then `refs: building
fork addon for FORK commit
4138fba0de96796ce64aa4e25636446e0297e373` (FORK unchanged
from 8e4c057). refs-r4 attempt 1 hung ~19 min in the apt
install step and was cancelled; attempt 2 restored the new
cache key and logged `fork addon stamp matches FORK commit
4138fba0…` — the addon the other runs built from this pin,
not a cached 8e4c057 renderer.

## Visual notes (eye-checked, light + dark samples per surface)

- File/language icon registry is the visible move: `.rs` rows
  carry the orange Rust brand mark in dock Explorer, edited-
  files cards and projects scene; `README.md` gets the blue
  MD mark; `Cargo.lock` keeps a lock-style glyph. Everything
  else in the seeded scenes reads as 8e4c057: lime dark
  accent, `Hand off`, `Resume session`, `Type / for commands`,
  long settings nav, clean seeded content, dock titlebar
  tooltip artifact as before. No WhatsNew/update dialog, no
  error toast in any sampled scene.
- Byte check vs `reference-8e4c057/`: 23 of 48 frames
  byte-identical (all 12 r4 frames, sidebar, composer,
  onboarding, machines, tasks-dark), 25 differ — every dock
  frame, transcript, find, palette, projects, terminal,
  tasks-light. Old-vs-new Δ8 on the moved frames is
  99.83–99.95: the icon/marker delta moves well under 0.2%
  of pixels past the Δ8 threshold in these seeded scenes.

## Re-measure 2026-12-23 (branch d28d60b, CI 51270456734 snaps)

Δ8 vs reference-12f9ba8, 48 frames: **18-surface mean 93.32**
(dock tabs one surface; unrounded 93.3157), per-image 92.55.
Sidebar 96.38, composer 96.28, onboarding 96.26, schedules
95.84, tasks 95.02, accounts 94.91, appearance 94.53, machines
94.38, requests 93.99, general 93.61, palette 92.72, picker
92.55, find 92.34, terminal 92.25, projects 92.11, dock 90.26
(history 87.19 worst tab), transcript 89.06, settings-agents
87.21. Headline matches the 8e4c057 re-measure (93.32) because
the seeded-scene ref movement is sub-0.2% of pixels (above)
and the Rune snaps are main f527438 + pin only; the owed
0.4.1 items (icon registry, Activity markers, Properties
fold, Tools sheets, live work-row naming) are mostly outside
or barely inside these seeded frames, so the number must not
be read as "0.4.1 ported". Below 93.5 gate vs latest main;
parity iteration owed. Bundled kokod pin 12f9ba8, CI 51270456734 green linux+windows
(fmt/clippy/test, kokod built at 12f9ba8, exe+installer,
bundled-daemon smoke, silent install/uninstall), unsigned.
