# Composer r88: send-and-advance in an idle thread

Judge: koko `4dcaca7` (v0.5.8). Evidence: v1
source at the pin (`composer/sendAdvance.ts` +
its test, `Composer.tsx` `onAdvance` /
`advanceHint`) and Rune's own named delta
(`send_chord`: "the advance half … is not
ported yet", docs/comp-r52.md). Re-verified on
current main (`11caac8`): the steer-or-send-and-
advance chord steered while running but idle it
sent in place, so ⌘↵ never moved the reader on.
No seeded frame carries the chord, so parity
frames bound the surface, not this slice.

## Gap (v1 behaviour)

- Idle in a thread, the chord sends, then opens
  the next thread in visible sidebar order
  (child rows are never targets; a collapsed
  project's threads are not next; a filter that
  hides the current thread advances by list
  order to the next shown one). After the last
  visible thread it opens a new draft in the
  current thread's project (a free chat's draft
  is a free chat).
- Advance waits for the send to settle accepted
  (or queued locally for an away machine): a
  failed send keeps the reader here, a send
  still in flight after 60s does not advance,
  and a reader who moved on meanwhile is never
  yanked back.
- The send button's tip names it while idle:
  "Send ↵ · Send & next ⌘↵" with the bound
  chord. While a turn runs the chord still
  steers, unchanged.

## Port

- `src/send_advance.rs`: v1
  `nextVisibleThreadId` 1:1, with its test
  cases (across projects/Recents last,
  collapsed/filter-hidden, unknown current).
- Wiring (`src/main.rs`): `send_chord` records
  the advance only when a plain send actually
  dispatched from an idle, non-Pal thread;
  `advance_pending` counts FIFO settles down to
  that send's own (queued follow-ups ahead of it
  settle first and never trigger it), with the
  60s deadline; `advance_settled` drops a
  failed/late/moved-on advance and otherwise
  opens the next visible thread or the new
  draft. `visible_thread_ids` lists the painted
  top-level rows in both sidebar views
  (Projects: plain capped list, open worktree
  clusters, open Snoozed in wake order, open
  Settled, Recents newest-first capped;
  Activity: the five sections in paint order,
  folded sections out, with their paint sorts).
  The send tip rides the bound chord's label.

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- New-chat background start (the chord in a new
  chat starts the thread in the background and
  leaves a fresh draft with the same project,
  workspace mode, and base branch, with its
  "Start in background" hint and feedback line):
  not built here; a new chat still sends in
  place.
- Away-machine `waiting` settlement and the
  hosted/remote-thread exclusion: Rune sends
  are local-daemon only and remote threads do
  not open, so neither state exists yet.
- Tray sections beyond queued (subagents,
  tasks, helpers), `@pastedN` inline token
  chip, sent-message preview "Edit as draft",
  rapid-press `effortPending`, and picker
  refusals: unchanged from r87.
