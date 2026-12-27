# Misc r47 — onboarding style picks persist/apply

Lane `feat/misc-r47` off origin/main `1b48e1e`. Judge:
koko v1 latest main re-verified `7d6028d` (gh api at
lane start) = pin/refs/bundled kokod, no chase owed.
v1 read as text (StyleScene.tsx, density.ts,
diffSettings.ts, iconMotion.ts, iconSets.ts,
composer/surface.ts, onboarding/model.ts).

## Audit (owed candidates, verified at 1b48e1e)

- NetworkIntro host: still absent (16 KB v1 + machines
  banner seam). ForkSheet 21 KB, ReportProblem 12 KB +
  problem-row/crash-file/staged-screenshot seams,
  CrashOffer depends on the report sheet.
- Toast motion/hover-pause: v1 toasts.tsx 25 KB
  (timers, collapsed stack, enter/exit/glide).
- Usage plan-value + ActiveHours: still absent.
- Timezone conversion: reset line/transcript/snooze
  still UTC-spelled, no tz database in build.
- Onboarding style picks: backdrop/density/diff only
  recorded an intent string; icon-set/composer set
  local fields with no patch; icon-anim local only.
  Every real store already exists in this build
  (background config, device prefs, dock diff store).

Picked: **onboarding style picks** — biggest slice
that completes end to end this lane; all six picks
now write the real v1 stores live.

## Landed

- Backdrop (v1 `applyBackdrop`): selected chip
  derives from the resolved background kind (none =
  Solid). Solid resets the variant background and
  the window material to solid; Gradient writes the
  first preset at window scope; Live aurora writes
  kind live/window/`lime-aurora` keeping other live
  fields; Image… queues the shell file panel
  ("Choose background image", image filter), imports
  under the existing quota, sets kind image/window
  keeping the saved fit. Failure paints v1's toast
  words on the notice pill ("Couldn't update the
  backdrop. … Change it anytime in Settings ›
  Appearance."). Persists through the background
  store live; seeded scenes edit in memory only.
  Glass-sidebar chip is not in this paint (04b022b
  chips), named deviation vs 7d6028d StyleScene.
- Icon set: patch `icon_set` now persists
  `koko.iconSet` in device prefs and loads back
  (anime/kubai/more; unknown reads default) — the
  Settings pack cards share the fix, they recorded
  only before.
- Animate icons: `motion.iconAnimation` device pref,
  on unless literally false (v1 iconMotion), loaded
  live, switch writes it. Icon-motion paint itself
  is still owed repo-wide.
- Composer style: patch writes `composer.shape`
  attached/flat/legacy; load keeps legacy exact
  (was folded to flat), Settings segmented paints
  legacy as Flat as before.
- Tool calls density: `transcript.density` device
  pref with v1 normalize (all/hide-successful/
  hide-all/minimal; hide-all paints Minimal in the
  segmented, as v1, and stays exact in the store
  until re-picked). Transcript filter consumer
  (memberVisible/visibleChunks) is still owed.
- Default diff layout: writes through the dock's
  `diff.settings` store (loads first so palette/
  whitespace/etc siblings survive), so the dock
  display menu's Default row follows the pick;
  settings mirrors the layout for paint before the
  dock loads live.
- `rest.onboard_backdrop/density/diff/icon_anim`
  local fields deleted; no intent strings remain
  in the style scene.

Seeded scenes unchanged: defaults (Solid, Anime,
animate on, Attached, All, Unified) paint exactly
as the deleted local fields did; no Δ8 claimed.

## Tests

- `onboarding_style`: backdrop picks write the
  background store (gradient preset/scope, live,
  image queues panel only, solid resets + material,
  other variant untouched, no intents).
- `settings`: device-prefs round-trip extended —
  iconSet/iconAnimation/density/diff-layout load,
  picks write the v1 keys, diff siblings survive.
- `dock`: onboarding diff default writes the device
  store, siblings survive layout-only picks.

## Still owed

NetworkIntro host, fork/report/crash dialogs,
sidebar thread context menu, toast motion/
hover-pause, usage plan-value + ActiveHours,
local-time conversion, export streaming,
problem-row treatment, transcript density filter
consumer, icon-motion paint, glass backdrop chip.
Not release-ready: unsigned, no device test.

Local gate: `cargo fmt` clean; targeted `cargo test`
still compiling under 12-lane memory pressure at
push — fmt/clippy/test gate is CI/merge lane's,
stated plainly, no local pass claimed.
