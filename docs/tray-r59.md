# Composer queued tray r59 — reveal slide/fade

Lane `feat/tray-r59`, base main `2d39651`.
Judge: koko `74e7be7` (`ComposerTray.tsx` QueuedRow,
`motion/kit.tsx` `revealTransform`, `motion/tokens.ts`,
read as text via gh api; delta `a29d4c6..74e7be7`
touches no app code). Audit: docs/tray-r58.md "Left"
— reveal motion, tray subagent/task/helper sections
(daemon data not held), toast-card refusals (repo-wide
§8), title/detail percent caps (no Rune percent cap),
seeded ref recapture. Taken here, smallest complete:
the actions cluster's reveal motion.

## v1 record (74e7be7)

- `revealTransform(shown)`: in — opacity 0→1 and a
  4px slide in from the right (`DISTANCE.micro`)
  over `DURATION.quick` 150ms `EASE.out`
  cubic-bezier(0.23, 1, 0.32, 1); out — opacity
  back to 0, slide back to 4px, over 100ms, same
  ease. First render at rest. Reduce Motion:
  opacity only (slide pinned 0).
- QueuedRow: actions wrapper carries
  `revealTransform(reveal)`; the trailing count
  carries `revealTransform(!reveal, false)`
  (opacity only), absolute at right 2 while
  revealed, pointer-events none while hidden.

## Ported

- `queued_reveal_motion` holds the v1 targets
  (shown 1.0/0px/150ms, hidden 0.0/4px/100ms);
  the actions cluster gets a stable key
  (`queued-actions-{id}`) across the rest/reveal
  branches plus `.opacity`/`opacity_motion` and
  `.offset`/`offset_motion` on
  `Curve::tween(secs, Easing::cubic(0.23, 1, 0.32, 1))`
  (Rune APIs verified at the pinned rev `8ed148e`).
  Rune `offset` lands at once under Reduce Motion,
  matching v1's opacity-only reduced reveal.
- At-rest seeded paint unchanged (opacity 0 under
  the existing wrapper, offset only shifts the
  parked cluster 4px further past the edge); no
  parity number claimed (96.4961/96.2044 vs
  `74e7be7` stands).

## Left (named, not hidden)

- Exit motion: unhover still swaps instantly —
  the hidden branch parks the cluster past the
  right column under an opacity-0 wrapper, so
  v1's 100ms out-fade in place and the trailing
  count's counter-fade need a single-position
  right column first. Queue slide/rise/leave
  (reorder slide, fresh-row Rise, Leave) also
  still owed.
- Tray subagent/task/helper sections, toast-card
  refusals, title 70% / detail 45%/30% caps,
  seeded queued-tray ref recapture vs `74e7be7`.
- Not release-ready: unsigned, no device test,
  scroll retest still pending.
- Gate: fmt on changed files locally (memory-bound,
  no full local build); CI on push is the gate of
  record.
