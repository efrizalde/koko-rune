# Composer r92: rapid effort presses accumulate

Judge: koko `4dcaca7` (v0.5.8). Evidence: v1
`apps/gpuix/src/Composer.tsx` `effortPending` /
`effortApplying` / `applyEffortPending` /
`effortKeyPress` — "Rapid presses accumulate
onto the pending target while a change is still
applying, so each press counts even before the
daemon answers." Re-verified on current main
(`8d5cb0b`, r91 landed): `step_effort_key`
stood down for any `target_busy`, so in a live
thread the first Ctrl+Shift+period applied and
every further press before the settle passed
through uncounted — the exact remaining item
r87 named and r88–r91 carried. No seeded frame
carries the press, so parity frames bound the
surface, not this slice.

## Gap (v1 behaviour)

- While an effort-key change applies, a press
  steps from the pending target
  (`effortPending ?? range.value`), queues the
  new target, and is consumed; the apply loop
  sends it once the in-flight change settles,
  and presses keep accumulating behind that.
- A press while another change applies (the
  picker, `changingModel && !effortApplying`)
  passes through rather than queueing a step
  from a stale value.
- A queued step drops when the apply fails
  (the error is named) or the thread/model
  identity moved under it, instead of landing
  on the new range. The ends of the range
  still pass through, queued value included.

## Port

- `src/main.rs`: `effort_applying` /
  `effort_pending` on `State` (v1
  `effortApplying` / `effortPending`).
  `step_effort_key` stands down only for a
  non-effort `target_busy`; while an effort
  switch applies it steps from the queued
  target (else the chip, which carries the
  in-flight step) and queues the result. The
  `threads.target.set` settle adopts the
  resolved target, then sends the queued step
  through the existing `pick_effort` path and
  re-arms `effort_applying`, so accumulation
  chains; an error settle or a thread move
  drops the queue with the existing rollback /
  no-clobber legs. The picker is locked while
  `target_busy`, so the thread is the identity
  leg that can move in Rune. Send stays gated
  on `target_busy` throughout, as v1's
  `changingModel` spans the whole apply loop.
- Wiring test: three presses queue
  medium → high → xhigh → back to high behind
  one in-flight switch, the settle sends the
  queued high, a further queued step drops on
  the error settle with rollback, a permission
  change applying passes the press through,
  and a thread move drops the queue unsent.

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- Tray sections beyond queued (subagents,
  tasks, helpers), `@pastedN` inline token
  chip, sent-message preview "Edit as draft",
  the remote-machine relay leg, picker
  refusals, and the new-chat background start:
  unchanged from r91.
- An effort press while a permission or
  interaction switch applies still passes
  through: Rune's three switches share the
  single-flight `target_busy`, where v1's
  `changingModel` covers model changes only.
