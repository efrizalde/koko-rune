# Settings r84 — Landing tint fade

Lane `feat/r84-settings`, base `03dc0db`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r83.md`: control-row landing,
the MCP section, cycle-on-press selects, and the
landing tint's 0.2s-in/0.4s-out fade. This lane
closes the tint fade, owed since r82.

## Comparison (v1 judge)

- v1 `settings/anchor.ts` + Section `lit` at
  `4dcaca7` (recorded in `docs/settings-r82.md`):
  the landed card tints `optionSelected`, fading
  0.2s in, holding to `LANDING_HOLD_MS` 700, then
  fading 0.4s out, unless Reduce Motion is on.
- The port painted the lit fill solid for the
  whole 1.1s hold+fade window, then cut to the
  card surface in one frame.

## Ported

- `landing_tint_alpha` in `src/settings.rs`: the
  curve as a pure function of elapsed seconds
  (linear 0.2s in, full to 0.7s, linear 0.4s
  out, gone at 1.1s), with `LANDING_TINT_SECS`
  naming the total the poll clock already used.
- `Settings.lit_alpha`, refreshed every
  `tick_landing` poll from the same clock that
  sets `lit_until` (the poll already continues
  while the tint is up, so the fade repaints);
  zeroed on expiry and on lighting. Reduce
  Motion and seeded no-tint scenes never light,
  as before.
- `Tokens.landing_alpha` carries the strength to
  `section_inner`, which blends the card surface
  toward the selected-rail fill (the port's
  `optionSelected` token) by that alpha; alpha 1
  is exactly the old solid tint, alpha 0 the
  plain card.
- Test `landing_tint_fades_in_holds_and_out`
  pins the curve at the fade/hold boundaries.

## Left (named, not hidden)

- Control-row landing (needs search-id keys on
  rows), the MCP section, and cycle-on-press
  selects (schedule editor, pairing expiry) —
  as r83 left them. Next owed: control-row
  landing.
- The fade is linear; v1's CSS transition easing
  is not reproduced frame-exact.
- Not release-ready: unsigned, no device test.

## Gate

- Verification recorded in the lane report; CI
  is the full gate (fmt + clippy `-D warnings` +
  test + snaps). 12-lane load makes local builds
  unreliable.
