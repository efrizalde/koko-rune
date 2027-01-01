# Settings r81 — Tabular digits

Lane `feat/r81-settings`, base `2b9ea82`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r80.md`: tabular digits, the
MCP section (needs the daemon-lane
`providers.list` catalog decode), landed-row
anchor, cycle-on-press selects, and the back
row's `autoFocus`. This lane closes tabular
digits, owed since r71 and named unforced in
r78 for want of a font-feature seam.

## Comparison (v1 judge)

- v1 at `4dcaca7` (read as text via gh api) marks
  `fontVariantNumeric: 'tabular-nums'` at:
  kit `NumberField.tsx` (the value input), kit
  `Slider.tsx` (the trailing value label),
  `settings/Storage.tsx` (`TABULAR`: the size
  `Value` labels, the `Progress` meter line, the
  `Freed …` line), and
  `settings/StorageWorktrees.tsx` (`TABULAR`: the
  group `about …` size and each row's size).
  `Accounts.tsx` usage-ring labels and the
  `Projects.tsx` worktree-clean sizes carry it
  too; neither paints in `src/settings.rs` today
  (the accounts ring is another surface, the
  clean row is not ported), so neither is claimed
  here.
- The port painted every one of those sites in
  the plain proportional face, so digit columns
  shifted as values changed (storage sizes
  stepping, slider values dragging, NumberField
  drafts stepping).
- The seam r78 missed: Rune's `TextStyle` takes
  CSS OpenType settings (`features`), documented
  with `'tnum' 1` as the example, at the pinned
  rev. `font()` in main.rs is `TextStyle::new`,
  so `.features("'tnum' 1")` rides it directly;
  no new dependency, no second text stack.

## Ported

- `tabular_font` + `label_tabular` in
  `src/settings.rs`: the one place the feature
  string lives; only the sites v1 marks take it,
  everything else keeps the plain face.
- Delegation NumberField input (all three rows
  share `delegation_number_row`), the kit-Slider
  port's value label (`theme_slider`), Storage
  size values (Database / Images and files /
  Terminal history, moving or not — the generic
  `value_row` stays plain for its non-size
  callers), the storage meter line, the
  `Freed …` line, and the Worktrees group/row
  sizes.
- The r74 delegation test now also pins the
  feature string and that size/weight ride
  untouched, with the plain face as the control.

## Left (named, not hidden)

- Accounts usage-ring and Projects
  worktree-clean tabular labels, as above: not
  settings.rs paint today.
- Landed-row anchor, the MCP section,
  cycle-on-press selects (schedule editor,
  pairing expiry), and the back row's
  `autoFocus` — as r80 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on `src/settings.rs`; CI is the
  full gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
