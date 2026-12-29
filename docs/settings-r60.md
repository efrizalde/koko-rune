# Settings popovers r60 — mouse focus return + max agents

Lane `feat/r60-settings`, base `origin/main` `b0cec00`
(pin/judge koko `52d4680`; settings-general 95.8550
vs reference-52d4680 stands, no Δ8 claimed here —
refs are not materialized in this worktree, so no
paint diff was measured or chased blind).

## Audit

`docs/behaviors-r49.md` §3 is stale for General:
Default agent/permissions (r48), settle rows +
Title agent + Stop silent + Global notes (r52),
Projects/OMP (r55/r56), compaction + quiet hours
(r58), account idle + storage filter (r59) all
landed, with outside-press scrims (in-pane + root
`select_outside_scrim`), type-ahead, hover
highlight and keyboard focus return. General has
no cycle-on-press select left. The remaining
gaps this lane could close inside settings files:

- Mouse paths never returned focus: an option
  pick or an outside press closed the popover
  and dropped focus, while Escape/Tab/Enter/
  Space returned it to the trigger (v1 kit Select
  `focusTrigger` on commit/close).
- Max agents (Behavior > Delegation) still
  cycled 1..16 one press at a time, patching on
  every press with no way to back out. v1 is a
  NumberField (min 1, max 16), not a Select; a
  popover over the range is the house-seam shape
  that stops the silent patching.

## Ported

- Option-row press, in-pane scrim press and root
  outside scrim press now take `Tx` and focus
  `select_trigger` after closing (empty trigger
  = no-op, as the keyboard path). Outside press
  still closes without picking.
- `SelectMenu::MaxAgents` on the r58 dynamic
  seam: options `1 agents`..`16 agents`, opens
  highlighting the saved value (clamped 1..16),
  change-only pick patches `max_active_children`
  once. Trigger is the house select at compact
  96, right-aligned in the Delegation row;
  anchor after Delegation (index 1), centre
  -(30 + 50.9) — section pad + half the
  two-line-desc row, the compaction-start
  formula. Closed paint otherwise unchanged
  apart from the trigger width (was label-hugging).
- Stale `select()` comment corrected (it still
  claimed first-slice cycle-on-press).

## Left (named, not hidden)

- Remaining cycle-on-press selects: schedule
  editor (computer/project/agent/model/account/
  effort + thread/delivery/missed/permission —
  left-aligned triggers on the 620 editor page,
  needs its own anchor seam, not the 680-column
  one) and pairing expiry (inside the pair
  dialog, clipped/scrolling).
- Max agents is a popover, not v1's typed
  NumberField; seeded scene/frame alignment for
  it (scene registration is `src/main.rs`,
  outside this lane) and its centre are unpinned
  until a snap exists.
- Popover fade/scale, closed-trigger type-ahead
  commit + trigger Enter/Space/arrow open,
  PickerMenu search/cap for >10 options (the
  16-row max-agents popover paints all rows),
  live provider options/marks.
- Settings-general paint: no cheap non-AA fix
  identified without the materialized refs;
  residual per r59 report is glyph phase/weight.
- Not release-ready: unsigned, no device test.

## Gate

- Test: `max_agents_popover_picks_instead_of_cycling`
  (opens on saved value, same-value pick patches
  nothing, pick 16 patches once and closes).
- rustfmt clean. Targeted local test was killed
  after ~21 min still cold-building dependencies
  under 12-lane RAM contention (no result);
  CI is the full gate (fmt + clippy
  `-D warnings` + test + snaps).
