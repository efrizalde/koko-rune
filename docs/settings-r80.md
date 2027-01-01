# Settings r80 — Closed select trigger keyboard

Lane `feat/r80-settings`, base `16f9f75`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r79.md`: tabular digits, the
MCP section (needs the daemon-lane
`providers.list` catalog decode), landed-row
anchor, cycle-on-press selects, and the back
row's `autoFocus`. This lane closes a gap those
notes did not name: every settings select
trigger was pointer-only in practice — focusable,
but not an unconditional Tab stop, and Enter,
Down, and Up on a focused trigger did nothing,
so a keyboard user could reach a select and not
open it.

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/controls.tsx` at
  `4dcaca7` (read as text via gh api): settings
  `Select` is a `PickerMenu` whose trigger is
  `SelectTrigger`; `apps/gpuix/src/composer/Menu.tsx`
  `PickerMenu` puts `tabIndex={disabled ? -1 : 0}`
  on the trigger wrapper and its `onKeyDown`
  opens on Enter, Space, Down, or Up
  (`setOpen(true)`). There is no closed-trigger
  type-ahead here — that is the kit `Select`'s
  (`kit/Select.tsx`), a different surface, so
  none is ported.
- The port's `select_mark` trigger was
  `focusable(true)` only: Rune's defaults are
  AppKit's (Space presses, Tab visits controls
  only with Full Keyboard Access), so Enter and
  the arrows were dead and Tab reach was
  conditional. The open popover's keys already
  matched (rest.rs: Escape/Tab close, arrows /
  Home / End move, Enter/Space pick, type-ahead,
  focus return).

## Ported

- `select_mark` in `src/settings.rs` (the one
  trigger every settings select paints, marked
  or not): `tab_always(true)` for v1's
  unconditional `tabIndex={0}`,
  `press_on_return()` so Enter opens as Space
  already did, and an `on_key` leg so Down/Up
  open a closed select. Pointer, Enter/Space,
  and arrows share the one press closure
  (`Rc`), so the legs cannot drift.
- `select_trigger_arrow` guards the arrow leg:
  while a popover is open the arrows belong to
  its highlight (rest.rs), never to a trigger
  re-press that would toggle it shut.
- The disabled trigger stays a non-stop, as
  v1's `tabIndex={-1}`.
- Test `select_trigger_arrows_open_only_when_closed`
  pins the arrow guard.

## Left (named, not hidden)

- The remaining cycle-on-press callers (schedule
  editor, pairing expiry) share this trigger, so
  their arrows ride the same press and cycle
  until their popovers land — the same deviation
  their Enter/Space already had, not a new one.
- Landed-row anchor, tabular digits, the MCP
  section, and the back row's `autoFocus` — as
  r79 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on `src/settings.rs`; CI is the
  full gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
