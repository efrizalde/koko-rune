# Tint r66 — own-message tint + thread-details glass

Lane `feat/r66-tint`, base origin/main `d537b01`
(pin koko `44e1640` v0.5.7). Judge read as text via
`gh api` at `44e1640`: `packages/koko-client/src/
ownBubbleColor.ts`, `apps/gpuix/src/settings/
OwnBubbleColor.tsx`, `apps/gpuix/src/environment/
Panel.tsx` (#2440 patch), `platform/translucency.ts`
recipe table. Audited `docs/refs-fa16153.md` (#2328),
`docs/refs-5172639.md` (shared-client move),
`docs/refs-44e1640.md` (#2440, r63-tint E0562 note).

## Own-message tint — ported

Salvaged from `feat/r63-tint` `e1439d0` (clean
cherry-pick onto `d537b01`, intent verified against
the shared `ownBubbleColor.ts` at the pin — presets,
normalize, converge all unchanged), with its compile
error fixed: the swatch was a closure taking
`impl Fn(&mut State)` in a parameter (E0562); it is
now the free fn `own_bubble_swatch(t, ...)` in
`src/settings.rs`. Nothing else from r63 was taken
blind; the rest of the slice was re-read against v1.

- `src/theme.rs`: `OWN_BUBBLE_PRESETS` (Default +
  lime/blue/pink/violet/amber/teal, exact hexes),
  `normalize_own_bubble_color` (plain trimmed
  `#rrggbb` only, else Default),
  `own_bubble_preset_for` (exact hex, custom matches
  none), `converge_own_bubble_fill` (pick as-is at
  4.5:1 vs theme ink, else mix toward white/black in
  1/40 steps). Unit test mirrors v1 cases.
- `src/settings.rs`: Transcript section row "Your
  message color" (26px swatches painting the
  converged fill, 2px accent rim + ink dot when
  selected, picked name beside, custom `+` opening
  the hex field: quick swatches + HSL sliders, valid
  hex commits, untouched `#0169cc` seed is not a
  pick). Per-device pref `transcript.ownBubbleColor`
  (null = Default), settings search entry
  `own-message-color`. Device-pref round-trip test.
- `src/main.rs`: `Tokens::ink_rgb` (theme ink as
  `0xRRGGBB`, v1 `inkRgb`) for convergence.
- `src/transcript.rs`: sent bubbles paint the
  converged pick; no pick keeps `t.bubble` exactly.

Known deviation, inherited and kept: v1 `ColorField`
commits per keystroke; Rune text fields report no
per-keystroke callback, so a valid custom draft
paints live via `own_bubble_effective` and persists
on Enter/close (`commit_own_bubble_hex`).

## Thread-details glass tint (#2440) — partial, blocked

#2440 is one line in v1: the environment overlay
fill goes `frostFill(g, 'menus', t.popover,
'frostMenu')` -> `'frostStacked'`. Recipe at default
Surface opacity (`platform/translucency.ts`):
frostStacked dark rgb(46,46,46) alpha 0.48, light
white alpha 0.60; frostMenu was 0.66 / 0.72. Solid
scope (`g.on` false) still paints `t.popover`.

Rune has no environment/thread-details panel to
paint: `thread_details_button` in `src/main.rs` is
an inert placeholder ("the environment panel itself
is not ported yet"), and no overlay surface exists.
So there is no fill to lighten without porting the
whole `EnvironmentPanel`, which is outside this
slice. Instead the exact #2440 recipe is recorded
at the button's doc comment in `src/main.rs` and
here, so the panel port starts from frostStacked,
not frostMenu. No dead helper was added for a
surface that does not exist.

Owed when the panel lands: overlay container
(width from dock, top/right 12px inset, padding 6,
radius 12, 1px `frostRim`/`borderLight` border,
`frostBackdrop(g, 'menus', 16)`) painting
frostStacked above, scaled by Surface opacity like
`composer_fill`'s glass arm.

## Parity honesty

No refs re-captured, no new parity number. Seeded
frames carry no own-bubble pick (Default), so seeded
paint is unchanged by construction; the tint only
paints after a user pick. Last measured figure and
its pin stand as in `docs/refs-44e1640.md`.
Not release-ready: unsigned, device retest pending.
