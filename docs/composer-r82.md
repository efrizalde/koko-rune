# Composer r82: compact queued tray, footer toggle, skill sections

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/parity-r81.md` v052 drags — queued-tray
73.19/77.03, composer-skill-insert 83.51/78.63 —
eye-checked against
`parity/v052/reference-4dcaca7/` frames vs seeded
snaps, plus v1 source at the pin
(`requests/ComposerTray.tsx`,
`composer/ActivitySlot.tsx`, `composer/Completion.tsx`,
`kit/controls.ts`, `ThreadPage.tsx` `hasComposer`).

## Fixed

- **Compact tray**: a normal thread publishes the
  tray toggle to the composer footer/single row
  (v1 `ActivityScope enabled={hasComposer}`), so
  the stack card paints no summary header and a
  queued-only tray with no hold is unlabelled
  (6px spacer, `unlabelled`). Rune painted both a
  36px "3 queued · 1 paused" header and a "Queued"
  label. Closed, the body collapses away and only
  the toggle remains. Card margin 8 -> 6
  (`StackedPanel`).
- **`activity_toggle` is v1 `ActivityToggle`**:
  queue-lines glyph + count, 26px, radius 6,
  hover fill held while open, summary tip. It
  rides the single row between editor and Send,
  and the footer left cluster after the
  interaction picker otherwise. Rune had no
  toggle at all once the header is gone.
- **Paused inline**: the queued row title shrinks
  beside its meta instead of growing across the
  row, so "Paused" sits after the words (v1
  `Title`/`Meta`), not on the right edge.
- **Skill list sections**: "Skills" / "Other
  agents" `SectionLabel`s (29/35px boxes) over
  the rows, list capped at v1 `listMax` 402;
  mortarboard glyph (`G.skill`) instead of a
  sparkle; attached row carries the selected
  tint (accent 0.12, 0.16/0.21 active) and the
  plain active row buttonSecondary, per
  `CompletionList` + `kit/controls.ts`.
- **Send tone**: v1 controls `send` — deep green
  `#35543f`/`#f6fcf4` on light, lime accent /
  `#192c1c` on dark — instead of text ink.
- **Seed framing**: the v052 capture frames the
  fixture thread idle at its transcript tail with
  Group by worktree on (both clusters open), then
  types the skill draft into the same thread with
  the queue still standing. `seed_queued_tray`
  now seeds Tail (not Work), idle (not Running,
  so no Stop/delivery pill), worktree groups on;
  `seed_skill_insert` builds on it. Steer tests
  set Running explicitly.

## Verification

`cargo fmt --check` clean; `ohmyrust audit`
0 errors. Local clippy/test/snap builds blocked
by disk quota (os error 122) on this VM, and CI
run 53133686218 was still queued behind the r82
swarm at lane end — clippy/test verdict, seeded
snaps eye-check and Δ8 for the four v052 frames
are owed from that run's artifact. No parity
number claimed in this lane.

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers) still have no Rune rows; the toggle
  counts queued only.
- `@pastedN` inline token chip, read-only
  `AttachmentTextPreview`, branch notice:
  unchanged from r81's remaining list.
- Shift-paste through the stray-typing redirect:
  unchanged from r81.
