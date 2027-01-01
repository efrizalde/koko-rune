# Settings r86 — Pairing expiry select popover

Lane `feat/r86-settings`, base `5829d3a`
(judge koko `4dcaca7` v0.5.8 = pin). No
`docs/settings-r85.md` on this base: the r85
settings lane (control-row landing, General) is
not merged here, so its owed list is read from
that lane's doc — keying the next pane's
controls, the MCP section, and cycle-on-press
selects. Keying needs the unmerged r85
mechanism, so this lane closes the smallest
independent owed item: the pairing expiry
cycle-on-press select, owed since r82.

## Comparison (v1 judge)

- v1 `environments/Dialogs.tsx` `DeviceAccess`
  at `4dcaca7`: "Access expires" is a kit
  `Select` (`size="sm" width={132}`,
  `testId="pairing-expiry"`, options `EXPIRY`:
  Never / In 1 hour / In 24 hours / In 7 days /
  In 30 days). Pressing the trigger opens the
  popover; picking an option sets the expiry.
  It never cycles.
- The port's trigger cycled `pair.expiry` on
  every press, so reaching "Never" from
  "In 30 days" took a full lap and no option
  list ever painted — the last settings-owned
  cycle select outside the schedule editor
  (the `select` doc comment names both).

## Ported

- `SelectMenu::PairExpiry`, a static menu on
  the existing kit-Select machinery:
  `toggle_select_menu` opens highlighting the
  current expiry, `select_labels` serves
  type-ahead, `pick_select` sets `pair.expiry`
  (no daemon patch; the value rides
  `access.pairing.create` as before), trigger
  key `pairing-expiry` for focus return. The
  global select keys (arrows/Home/End/Enter/
  Space/Escape/Tab/type-ahead in rest.rs) come
  with the machinery unchanged.
- The popup builder is shared:
  `select_popup` extracted from
  `select_menu_view` (same rows, hover
  highlight, check, focus return), so the
  dialog popover and the pane popovers cannot
  drift. `pair_dialog` paints it item-aligned
  over the expiry trigger (selected row centred
  on the trigger, popup right edge on the
  trigger's, width trigger 132 + 20 like every
  kit popup), with the outside-press scrim
  closing without picking.
- The trigger takes v1's 132 width.
- Closing the dialog (close button) and
  opening it fresh clear a stale popover.
- Test `pair_expiry_select_picks_instead_of_cycling`
  pins open-on-selected, pick, re-press close,
  and labels.

## Left (named, not hidden)

- Control-row landing beyond General (r85
  mechanism unmerged on this base), the MCP
  section, and the schedule editor's
  cycle-on-press selects — as r85 left them.
  Next owed: schedule editor selects, or the
  MCP section.
- The popover anchors to the trigger row
  inside the dialog's scroll body; a dialog
  scrolled far from the row keeps the popup
  with the row, as v1's anchored popover does.
- Not release-ready: unsigned, no device test.

## Gate

- Verification recorded in the lane report; CI
  is the full gate (fmt + clippy `-D warnings` +
  test + snaps). 12-lane load makes local builds
  unreliable.
