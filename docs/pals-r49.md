# Pals card drag reorder (r49 lane PALS)

Base: `origin/main` 53e4a79. v1 judge: koko
`7d6028d`. Recorded from v1 as text:
`apps/gpuix/src/pals/palReorder.tsx` (295 lines),
`palOrder.ts`, `palOrder.test.ts`, and the `PalCard`
half of `PalsSection.tsx`.

## Audit (what was actually left)

behaviors-r48 §2 candidates: memory feed/popover,
card drag reorder, `pals.channels.changed` consumer,
pal-thread filtering, delete confirm shape. The
channels consumer already landed (r46: detail +
settings Chat apps re-read on the push, main.rs
`PalChannelsChanged`); pal-thread filtering already
lands (list fold + `prune_pal_threads`, remote ids
included). Drag reorder was the real remainder:
menu Move up/down + the saved `pals-order.json`
landed r39, but cards could not be dragged. This
lane takes it.

## Landed

- `CardDrag` state on `PalsUi` (v1
  `PendingDrag`/`PalDrag`): a primary press arms a
  pending drag over all card ids (shown or past the
  fold, v1 `allIds`); under two cards, none.
- 6px threshold before it lifts (v1 `THRESHOLD`), so
  ordinary clicks still open the Pal. While active:
  the source card dims to 0.28, the target slot
  takes v1's link wash (fill 0.12/0.16, border
  0.65/0.72 light/dark), the corner overflow hides,
  and a lifted ghost card (v1 `PalDragGhostCard`:
  radius 11, link border 0.55/0.65, popover fill,
  10/24 shadow, ringed 28 avatar + 600 name) rides
  the section at slot + pointer travel.
- Target slot is v1 `gridTargetIndex` over the shown
  slots (hit first, else nearest centre) on the
  fixed grid geometry (`card_slot`, 54.5x68).
- Drop commits via v1 `commitMovePal` /
  `movePalInOrder` (clamped, offscreen saved ids
  kept as a tail, persisted live-only to
  `pals-order.json`); menu Move up/down now shares
  the same commit path. Escape / cancelled gesture
  keeps the order (Rune drag `cancelled()`). Either
  way an active drag eats the release press once
  (v1 `consumePalDrag`), so dropping never opens
  the Pal; a press that never lifted is a click.
- Seeded `pals-drag{,-dark}` scenes + CI snaps. No
  v1 ref frame for a mid-drag grid exists in the
  parity set, so no parity % is claimed.

## Honest deltas / owed

- Slots are the fixed grid geometry, not measured
  card rects (v1 `measureSlots`); at sidebar widths
  where flex cards differ from 54.5 the target edge
  can sit a few px off v1's. The ghost fill is the
  popover token, not v1's glass `denseFloat`.
- No grabbing cursor (no cursor API used here yet);
  v1 also cancels when the pointer leaves the
  capture layer — Rune's cancelled-up covers
  Escape/focus loss, leave-window is untested.
- Memory feed/popover and delete-confirm
  AlertDialog shape still owed (unchanged).
- Not release-ready: unsigned, no device test.

## Gates

fmt clean local; ohmyrust audit 0 errors / 101
warnings. Unit test mirrors v1 `palOrder.test.ts`
move/grid cases plus the full gesture (threshold
click, drop commit + press eaten, cancel keeps
order, offscreen tail); frame test drags Scout
onto Milo's slot through the real pointer path
(ghost paints, order commits, release press eaten,
plain click still opens — it caught stale press
suppression when the release lands on the target
card, fixed by clearing on the next press, v1's
250ms window). Local test memory-starved under
the swarm, CI is the gate stated plainly: linux
success at `5ae694c` (run 52073221412,
fmt/clippy `-D warnings`/test/snaps) after three
recorded fix rounds (clippy casts, a sed-clobbered
hue expectation restored, the two test failures
above). Seeded drag snaps eye-checked light+dark
(ghost lifted, source dimmed, target wash clean).
Windows job in progress at report.
