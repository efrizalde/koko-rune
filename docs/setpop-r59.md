# Settings popovers r59 — account idle + storage project filter

Lane `feat/setpop-r59`, base main `2d39651`
(pin/judge koko `74e7be7`, parity 96.4961/96.2044
stands; no Δ8 claimed here).
Judge read as text at `74e7be7`:
`settings/StorageWorktrees.tsx`, `settings/Accounts.tsx`,
`settings/controls.tsx` (Select: non-compact, trigger
min 144 / max 248, PickerMenu below/end-aligned,
search past 10 options — house seam paints the kit
item-aligned surface instead, deviation carried from
r48/r55/r57/r58, not new).

## Audit

r58 "Left" remaining cycle-on-press selects: Storage
worktrees project filter, schedules
(model/effort/account/machine/thread + project/agent/
delivery/missed/permission in the editor), pairing
expiry, account idle-compaction; max agents is a v1
NumberField still cycling. This lane takes the two
that sit on the 680 settings column and share the
r58 dynamic seam: account idle (Accounts pane) and
the Storage worktrees project filter (section-header
accessory). Schedules live on the editor page (own
card geometry) and pairing expiry inside the clipped,
scrolling pair dialog — both need their own anchor
seam, left named below. Every press previously cycled
the value with no menu and no way to back out.

## v1 record (74e7be7)

- `Accounts.tsx` IdleRow: `AccountIdleCompactionSelect`
  (Compaction.tsx) in a PaneRow, only for idle-capable
  harnesses; Use default + the three
  `IDLE_COMPACTION_OPTIONS` modes; a pick writes
  `providers[kind].idle_compaction[instance]`, Use
  default deletes the instance key.
- `StorageWorktrees.tsx`: filters accessory only once
  rows exist; project Select (All projects + groups,
  only when >1 project) beside the Show segmented;
  `onChange` sets the project and clears the outcome.
- Kit Select surface as recorded r48/r55/r57/r58:
  item-aligned, open highlights selected, re-press
  closes, arrows clamp, Enter/Space pick,
  Escape/Tab close, change-only `onValueChange`,
  type-ahead, outside-press closes without picking,
  hover takes the highlight, focus returns to the
  trigger.

## Ported

- `SelectMenu::{AccountIdle, StorageProject}` on the
  dynamic seam (snapshot options/selected/target/
  centre/width/right/trigger, r58 sized toggle).
  Accounts and Storage panes now insert
  `select_menu_view` (anchors after the master-detail
  card / after the Worktrees section), so the r58
  outside-press scrim, hover highlight, type-ahead
  and focus return cover both for free.
- Account idle: trigger is the house select at 190
  (was label-hugging), right inset 16 past the seam
  pad (card border + right px 22 + row pr 12 = 35),
  centre -135.5 from the anchor after the 420 card
  (idle row centre 284.5 from card top: settings
  card y313-448 in the refs, idle row third at 45
  pitch). Pick is change-only and writes what the
  cycle wrote, via `account_set_idle` split out of
  `account_cycle_idle` (cycle kept `#[cfg(test)]` for
  the seeded/unit path, like `cycle_omp_profile`).
- Storage filter: trigger is now a select (chevron,
  190) instead of a plain button, matching v1's
  Select shape. Centre is computed at paint from the
  painted card height (total row + group headers +
  worktree rows at their row pitches, desc lines
  estimated at ~62 chars in 451) back up to the
  header trigger; right inset from the estimated
  segmented-track width beside it (13/500 label
  advances, 25 pad per segment). Both estimates are
  named in code; a frame test would pin them (see
  Gate). Pick compares values, not index: a stored
  project that left the list highlights All projects
  and picking it clears the filter; a real change
  clears the outcome, as v1 `onChange` does (same-
  value pick keeps it — house change-only deviation).
- Closed paint otherwise unchanged apart from the
  two trigger shapes above (190 select; storage
  trigger gains the chevron v1 paints). No seeded
  scene: scene registration lives in `src/main.rs`,
  outside this lane's settings files; owed below.

## Left (named, not hidden)

- Remaining cycle-on-press selects: schedules editor
  (machine/project/agent/model/account/effort +
  thread/delivery/missed/permission), pairing expiry
  (inside the pair dialog — needs a dialog-overlay
  anchor, the seam assumes the 680 column); max
  agents is a v1 NumberField (min 1, max 16) still
  cycling here.
- Seeded scene/snap + frame alignment test for these
  two popovers (main.rs/CI, outside lane files);
  storage centre/track-width estimates unpinned
  until then.
- Popover fade/scale, closed-trigger type-ahead
  commit + trigger Enter/Space/arrow open, PickerMenu
  search/cap for >10 options, live provider
  options/marks.
- Not release-ready: unsigned, no device test.

## Gate

- Test: `account_idle_and_storage_project_select_popovers_pick`
  (account: open on saved mode, change-only no-patch,
  re-press close, Use default deletes instance key
  with sibling surviving; storage: pick sets filter
  + clears outcome, All projects clears a stored
  project that left the list).
- `cargo fmt` on the changed file clean. No local
  build/test in lane (memory-bound round); CI is the
  full gate (fmt + clippy `-D warnings` + test +
  no-JS/Python + snaps).
