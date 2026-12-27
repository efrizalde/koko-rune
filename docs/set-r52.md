# Settings r52 — Threads settle select popovers

Lane `feat/set-r52`, base `origin/main` `30853b7`
(r51 merge). Judge: koko `7d6028d`, re-verified
latest main at lane start (`gh api
repos/efrizalde/koko/commits/main` =
`7d6028db3a54…` = pin, no chase owed), read as
text (`settings/primary.tsx` Threads section).
Audit source: `docs/behaviors-r49.md` §3 +
`docs/set-r51.md` left tail, re-verified against
code at `30853b7`:

- Shortcut recording/rebind registry real
  (`keybindings.rs`, `KbPending`); notification
  rows + test notification real; storage factory
  reset dialog + reclaim progress/poll real
  (r50); composer-style cards + material opacity
  paint real (r51).
- Still owed, named: popover selects beyond
  General's two, icon-set artwork (pick records
  only), hardcoded reads (GitHub "Connected",
  Linear "Connect", skills "Synced", Marketplaces
  "2 sources", Driver "Ready", About update
  check), OS translucency substrate, theme
  cross-fade/macOS poll.
- The Threads settle selects (Auto-settle
  inactive threads, Archive settled threads)
  still cycled on press — every press silently
  rewrote the daemon field to the next choice,
  no way to see the menu or back out. Smallest
  complete next slice: same pane, same kit
  Select seam as r48, choices + patch paths
  already real.

## v1 record (7d6028d)

- `primary.tsx` Threads: both rows are kit
  `Select` (`settings-older-after`,
  `settings-archive-settled-after`), painted only
  when the daemon document carries the field
  (`!== undefined`), options
  `OLDER_AFTER_CHOICES` (7) /
  `ARCHIVE_SETTLED_AFTER_CHOICES` (4), pick
  writes `older_after` / `archive_settled_after`
  via `updateSettings`.
- Kit Select settings surface (r48 record):
  radius 10, 21px rows, 12px check, popup
  trigger + 20 wide, item-aligned over the
  trigger, open highlights selected, re-press
  closes, ↑/↓/Home/End clamp, Enter/Space pick,
  Escape/Tab close, change-only `onValueChange`.

## Ported

- `SelectMenu::{OlderAfter, ArchiveSettledAfter}`
  join the r48 popover state machine:
  `toggle_select_menu` opens highlighting the
  saved choice (unknown/absent value opens on
  the first choice, as the trigger paints),
  `move_select_active` clamps, `pick_select`
  closes and patches the wire field
  (`older_after` / `archive_settled_after`,
  riding `settings.update` through the existing
  outbox) only on an actual change. Keyboard
  already generic in `rest::key`; tab switch
  already closes.
- Settle triggers open the popover instead of
  cycling. Popup 210 = 190 trigger + 20,
  item-aligned over the trigger, anchored
  zero-height after the Threads section offset
  up over the rows below (archive row counted
  only when present), so flow never pushes and
  seeded scenes (fields absent) are unchanged.
- Seeded scene `settings-general-settle-select`
  (both fields present, Auto-settle popover
  open) for visual judging; no v1 ref frame for
  the open state, no parity number claimed.
- Tests: `settle_select_popovers_pick_and_patch`
  (open highlight, clamp, change-only patch,
  re-press close, unknown value),
  `settle_select_popover_aligns_over_trigger`
  (frame: selected option row over each trigger,
  popup right of trigger).

## Left (named, not hidden)

- Remaining cycle-on-press selects (Projects
  settle/project, schedules, pairing, compaction,
  quiet hours, max agents, rest of settings)
  still cycle; each needs its anchor geometry.
  Landed popover still owed outside-press
  dismissal, type-ahead, fade/scale, focus
  return (r48 tail, unchanged).
- v1 Threads rows still absent here: Title
  agent and Stop silent agents selects, Global
  notes select (primary.tsx) — not in this
  slice, named for the next General pass.
- Icon-set artwork, hardcoded reads, OS
  translucency substrate, contrast boost
  records-only, theme cross-fade/macOS poll:
  unchanged.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` clean; `ohmyrust audit --changed`
  0 errors (6 pre-existing large-file/clone/
  raw-bool warnings in touched files).
- Local targeted tests + CI run id in the lane
  report; CI is the full gate (fmt + clippy
  `-D warnings` + test + no-JS/Python + snaps).
