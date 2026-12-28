# Terminal/find r55 (agent menu, resize, blink, glyphs, find placement)

Lane `feat/termfind-r55` off origin/main `e59b61c`
(r54 merged 96.4077/96.0904 vs koko `a29d4c6`,
terminal 95.7500, find 95.5550). Koko main
re-verified `a29d4c6` at lane start; v1 judge
`terminal/Terminal.tsx` + `glyphs.ts` + `fit.ts`,
`find/{model,store,useFindJump}.ts(x)` and the
Transcript reading-position wiring read as text
at that pin.

## Audit

- Agent menu: rows/filter/keyboard already match
  (`agent_clis` = selectableProviders + available
  + binary, Cursor/Grok rule). Real gap: v1
  `create()` is busy-guarded — one create in
  flight, a second pick opens no tab. Rune queued
  every pick (double tab, pending kinds FIFO).
- Resize: fit/select/list/lag already fit before
  replay. Gap: `In::Created` subscribed without
  fitting, so a create clamped to 20 cols (or
  answered at another size) drew its replay at
  the wrong width until the next bounds change;
  it also subscribed the last session even when
  the created id already existed in the list.
- Blink: 600 ms/DECSCUSR/outline/hidden-window
  all landed; the named owed line was reduced
  motion ("no signal in this app yet"). v1
  `blink = … && !REDUCED_MOTION && …`. Rune's
  `Cx::is_reduced_motion` is that signal, read
  in the view.
- Glyphs: BOX weight table re-verified against
  v1 `glyphs.ts` at `a29d4c6` entry for entry
  (125 box + quadrants/shades/eighths): exact,
  no change. Seeded terminal paint residual is
  the shared text-AA floor (r45/r46), not glyphs.
- Find placement/paging: third-down placement
  (r50), paging/prepend/wrap-replace and
  thread-switch close already match. Named owed
  gap: reading-row first jump — first settle
  always used the tail default (`firstIndexFrom`
  with no position), so ⌘F from mid-thread
  jumped to the last hit instead of forward
  from where the reader is.

## Landed

- Create busy guard: `create_command` refuses
  while a create is in flight (`pending_cli`
  non-empty, v1 `busy`); `disconnected` clears
  the pending queue so a socket drop cannot
  block creates forever (v1 `finally`).
- Created fit: `In::Created` resolves the
  session by id, `ensure_pane_size` before
  `ensure_subscribed` (v1 `attach`).
- Reduced-motion blink: `cursor_blinking` /
  `tick_blink` / `cursor_paint` take the flag;
  view reads `cx.is_reduced_motion()` and passes
  it to the dock terminal and the account-sheet
  login terminal (paint solid even mid
  blink-off); both screens tell their blink
  timers through layout (`Terminals::
  set_reduced_motion`, `State::reduced_motion`),
  so no 600 ms poll/rebuild under reduced
  motion. Seeded scenes paint unchanged
  (headless signal off, cursor uninitialized).
- Reading-row first jump: live turns report
  viewport intersection (`on_intersection`,
  live slice only, seeded handler-free); Rest
  tracks visible reading seqs per thread
  (user seq, else assistant seq — v1
  `user ?? work[0] ?? answer`, work seqs are not
  carried on Rune turns), topmost visible is
  the reading seq, a report for another thread
  resets the set. First-page settle now
  `first_index_from(hits, reading_seq)`; before
  any report the tail default stands, as v1
  with no position.
- Tests: extended
  `cursor_blink_outline_and_agent_cli_create`
  (reduced-motion solid + timer stopped, busy
  guard, disconnect unblocks, created resize
  before subscribe) and new
  `find_first_jump_goes_forward_from_reading_row`
  (topmost visible, cross-thread reset, settle
  lands first hit at/after reading seq).

## Measured

CI `52201952280` linux green at `cf89e9b`
(fmt + clippy `-D warnings` + workspace test
incl. the new/extended tests + gates + snaps
127; windows still in progress at record time,
no windows claim; local test lock-starved by
the 12-lane swarm, CI is the gate). Δ8/255
whole-frame 1280x820 from its snaps artifact
vs `reference-a29d4c6`: terminal light
95.9567 / dark 95.5413, find light 95.7251 /
dark 95.3828 — the r54 numbers (95.96/95.54,
95.73/95.38) frame for frame, no regression.
Behaviour slice; no parity gain claimed.

## Left (named, not hidden)

- Find already-in-view no-scroll: Rune has no
  unless-visible anchored placement, so a jump
  to an on-screen match still re-places
  third-down where v1 holds still (r50).
- Older-history paging stays whole-transcript
  load (perf, not behaviour); folded code-block
  expansion and local find dates unchanged.
- Agent menu "New terminal on…" machine submenu
  and Browser/Changes/PR/Review/Recap rows
  (dock chrome, other lanes).
- Reduced-motion timer flag refreshes on layout;
  paint reads the live `Cx` signal every view,
  so an OS toggle paints correctly at once and
  the timer follows at the next layout.
- Not release-ready: unsigned, no device test.
