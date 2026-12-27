# Settings r48 — General select popovers

Lane `feat/set-r48`, base `origin/main` `f28121a`
(r47 merge). Judge: koko `7d6028d`, read as text via
`gh api` (`kit/Select.tsx`). Audit source:
`koko-rune-behaviors-left.md` §3 (stale r36),
re-verified against code at `f28121a`: shortcut
recording (`keybindings.rs` recorder + registry),
window material (`VariantMaterial` model, persist,
advanced rows), storage factory reset (dialog +
bundle run), settle rows (`older_after` /
`archive_settled_after`), and the memory scope
popover had all landed since r36. The named gap
still real: select menus cycle on press instead of
opening a popover (settings, schedules, pairing,
compaction, quiet hours, max agents, default
agent/permissions, memory scope since fixed).

Picked the smallest complete slice: the two
always-visible General selects (New threads >
Default agent, Default permissions), whose choices
and daemon patch paths already existed. Settle and
the remaining cycle selects keep their press until
their popover lands the same way.

## v1 record (7d6028d, kit/Select.tsx)

- Settings surface: radius 10, 1px border,
  `bg-popover`, no body padding, 21px rows, 10px
  sides, row radius 10, 12px check on the selected
  row, highlighted row takes the secondary-hover
  wash.
- Placement: `alignItemWithTrigger` on settings —
  popup over the trigger, selected row aligned to
  the trigger value, popup 1px right of the
  trigger, rows `anchor + 20` wide, kept inside
  the window.
- Open highlights the selected option; trigger
  press while open closes. Pick commits and
  closes; `onValueChange` fires only when the
  value changed.
- Keyboard: ↑/↓/Home/End move the highlight
  clamped (no wrap), Enter/Space pick, Escape and
  Tab close, Escape belongs to the innermost
  overlay.

## Ported

- `Settings.select_menu` / `select_active`
  (session-only), `SelectMenu::{DefaultAgent,
  DefaultPermission}`; `toggle_select_menu` opens
  highlighting the selected option or closes on
  re-press, `move_select_active` clamps,
  `pick_select` closes and patches
  (`default_provider` / `default_permission_mode`,
  existing wire mapping) only on an actual change.
- Both General triggers open the popover instead
  of cycling. Popup paints v1 settings-surface
  metrics (164 = 144 trigger + 20, 21px rows,
  check, active wash), item-aligned over the
  trigger and clamped to the pane top, floating
  on a zero-height anchor after its section like
  the memory scope menu — no flow push, seeded
  scenes unchanged while closed.
- Keyboard in `rest::key`: while open, Escape/Tab
  close, ↑/↓/Home/End move clamped, Enter/Space
  pick, ahead of the other settings keys.
  Switching settings tab closes the popover.
- Seeded scene `settings-general-select` (agent
  popover open) for visual judging; no v1 ref
  exists for the open state, no parity number
  claimed.

## Left (named, not hidden)

- Remaining cycle-on-press selects (settle rows,
  schedules, pairing, compaction, quiet hours,
  max agents, and the rest of settings) still
  cycle; each needs its anchor geometry.
- Outside-press dismissal, type-ahead, fade/scale
  animation, and focus return to the trigger are
  owed (trigger re-press, pick, Escape, and Tab
  close today — same limit as the scope menu).
- Agent options are the seeded `AGENTS` table the
  trigger already cycled (live `providers.list`
  order/disabled state owed, pre-existing).
- Not release-ready: unsigned, no device test.
- Gate honesty: `cargo fmt` clean; targeted
  `cargo test select_popover_toggle_pick_and_clamp`
  did not finish locally (shared target lock held
  by other lanes ~13min, then cold own-target
  build killed at ~23min still in the main crate
  under 12-lane contention) — the test is in tree
  (`settings::tests::select_popover_toggle_pick_and_clamp`)
  and the merge lane's CI fmt/clippy/test must
  gate this slice. No ohmyrust binary on PATH.
