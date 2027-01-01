# Settings r79 — Arrow-key nav row focus

Lane `feat/r79-settings`, base `ffd21ee`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r78.md`: tabular digits, the
MCP section (needs the daemon-lane
`providers.list` catalog decode), arrow-key row
focus, landed-row anchor, and cycle-on-press
selects. This lane closes arrow-key row focus:
the nav rows took pointer presses only, so a
keyboard user could not Tab to a tab/result row,
pick it with Enter/Space, or move between rows
with the arrows.

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/SettingsScreen.tsx`
  at `4dcaca7` (read as text via gh api): the back
  row, every tab row, and every search-result row
  carry `tabIndex={0}`; Enter/Space pick the row
  (`select`/`selectResult` with the keyboard flag,
  back closes); Down/Up on a tab row call
  `moveTabFocus`, on a result row
  `moveResultFocus` — both step one row, clamp at
  both ends (never wrap), focus the target, and
  scroll it into view. The back row has no arrow
  leg. Rows paint no focus ring in v1 (hover fill
  only; focus feeds the icon motion).
- The port painted the rows and their pointer
  picks, and Enter in the search field picked the
  first result (r70), but no row was focusable.

## Ported

- `nav_focus_target` + `nav_row_keys` in
  `src/settings.rs`: the clamped one-row step over
  the painted row keys, focusing the target and
  scrolling it into view inside `settings-tabs`
  (the dock outline's `on_key`/`tx.focus` seam).
- Back, tab, and result rows are
  `focusable + tab_always + press_on_return`
  (v1 `tabIndex={0}`, Enter/Space pick the same
  row a click does); tab/result rows also take
  `on_key(nav_row_keys(...))` over their painted
  key order, so arrows cannot drift from paint.
  No kit focus ring: v1 rows paint none.
- Test `nav_arrow_focus_clamps_like_v1` pins the
  step and both clamps.

## Left (named, not hidden)

- The back row's v1 `autoFocus` on settings open
  is not ported: focus-on-open touches surfaces
  outside this lane and would steal focus from
  wherever the opener left it.
- Tabular digits are not forced, as r78 left
  them: no font-feature seam found.
- The `Tools the Coordinator may use` MCP
  section, as r78 left it: needs the daemon-lane
  `providers.list` catalog decode
  (`coordinator_mcp_servers`) first.
- Landed-row anchor, cycle-on-press selects
  (schedule editor, pairing expiry) — as r78
  left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on `src/settings.rs`; CI is the
  full gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
