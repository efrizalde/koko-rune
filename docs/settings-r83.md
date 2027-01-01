# Settings r83 — Back-row autoFocus

Lane `feat/r83-settings`, base `e45db3e`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r82.md`: control-row landing,
the MCP section, cycle-on-press selects, the back
row's `autoFocus`, and the landing tint fade.
This lane closes the back row's `autoFocus`,
owed since r79.

## Comparison (v1 judge)

- v1 `settings/SettingsScreen.tsx` at `4dcaca7`:
  the `settings-back` row is
  `tabIndex={0} autoFocus`, so opening Settings
  mounts with the keyboard on "Back to
  workspace" — Enter/Space close at once, Tab
  starts from the nav top. A search/deep-link
  landing then moves focus to the aimed heading
  ~80ms later (r82), over the back row.
- The port's back row was focusable and
  Enter/Space-close (r79) but nothing focused it
  on open: the keyboard stayed wherever the
  opener left it, so the first Tab/Enter acted
  on the surface behind Settings.

## Ported

- `Settings.was_open` + `take_back_autofocus` in
  `src/settings.rs`: the closed-to-open edge,
  observed in the existing `tick_landing` poll
  (the r82 seam — openers across the app set
  `settings.open` directly, so the edge is
  detected, not hooked per opener). On the edge,
  `tx.focus_when_shown("settings-back", false)`:
  mount focus with no ring (v1 rows paint none),
  when-shown so a poll ahead of the first
  settings frame cannot drop it.
- Staying open never re-takes focus (tab picks
  keep the keyboard); closing re-arms the next
  opening. A landing aim still wins afterwards:
  its heading focus replaces the pending
  when-shown request, as v1's 80ms focus does.
- Test `back_row_autofocus_fires_once_per_opening`
  pins the edge, the stay-open no-op, and the
  close/reopen re-arm.

## Left (named, not hidden)

- Control-row landing (needs search-id keys on
  rows), the MCP section, cycle-on-press selects
  (schedule editor, pairing expiry), and the
  landing tint's 0.2s-in/0.4s-out fade (paints
  solid for hold+fade) — as r82 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on touched files; CI is the full
  gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
