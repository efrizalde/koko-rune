# Delta lane A: v1 62b5248..141fec4 desktop port

Recorded from v1 source at 141fec4 (gh api patches for
593bf23, 2986c5c, 8f381e6, 434ec23, f6b138f), ported
piece by piece, v1 as judge.

- Usage rings (593bf23 + 2986c5c): the rail had no
  provider rings, so `RailUsage` lands whole from the
  existing `usage.limits` data (asked at startup and on
  `usage.limits.changed`): one ring per provider kind
  (default account entry), 5h arc above the 11px logo
  taking 40% of the drawable circumference, Weekly 60%
  below, tightest valid reading per window
  (`windowLabel` + `bindingLimit` ported), one full
  ring for other quotas, fill by the reader's
  direction, warning/critical tones, stale dimmed to
  half, per-window aria ("Claude Code: 5h 38 percent
  used, ..., Weekly ..."), click opens Usage > Limits.
  Seeded scene `rail-usage{,-dark}`. Owed: hover card
  (UsageCard), untracked-provider filtering, account
  dot, draw-in animation.
- Queued Steer at rest (8f381e6 + 434ec23 wording):
  the queued tray itself was missing (queue.add/steer
  leftover), so the queued section lands: `queue.list`
  on thread open + queue/hold event re-reads, summary
  header ("3 queued · 1 paused"), hold label + Resume
  (`queue.resume`), 28px rows with move/edit/merge/
  pause/remove (`queue.move/update/merge/set_paused/
  remove`, pause gated on `queue.pause.v1`), edit loads
  text-only follow-ups into the composer and saves in
  place. Steer (`queue.remove` then `threads.steer`)
  shows at rest on every row while the running turn
  can take one (`canSteer` kinds); actions before it
  collapse and reveal on hover/focus, remove keeps its
  26px slot, so Steer never moves. Lone row with no
  images pinned with all actions; paused/non-steerable
  rows plain hover reveal. Seeded scene
  `queued-tray{,-dark}`. Owed: subagent/task/helper
  tray sections, merge attachment-order confirmation,
  structured update previews, image thumbnails,
  queue.add send path (composer send still steers
  directly), steer feedback toasts, Alt+Arrow move.
- Dock changes filter (f6b138f): Filter files field
  above the changed-file list (seeded + live),
  case-insensitive path match including `old_path`
  (now parsed), composed/decomposed Latin names match,
  header reads "N of M files" while filtering, count
  beside the field when nothing matches, "No files
  match this filter." empty state. Full-tree actions
  keep the unfiltered tree (Open all opens the tree's
  first file; stage/discard/commit/copy-patch do not
  exist in this dock yet and must not read the filter
  when they land). Seeded dock-changes scene now
  paints the field, so its snap moves vs older refs.
