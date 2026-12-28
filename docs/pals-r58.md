# Pals group older-page trigger + dialog Escape (r58 lane)

Base: `merge/r56` 891b5a6 (r56+r57 merged).
v1 judge: koko `a29d4c6`
(`apps/gpuix/src/pals/GroupChat.tsx`,
`apps/gpuix/src/pals/CreateGroup.tsx`,
`apps/gpuix/src/kit/Button.tsx` + `controls.ts` +
`Sheet.tsx`, read as text).
Verified landed first: r56 pals f327784 (memory
scope popover outside/hover/type-ahead + Pals CI
frames) and r57 pals 7e425cd (group-detail member
row Enter/Space) are both in the base; neither is
duplicated. Next owed group pieces taken:
older-page trigger and dialog focus/Escape
(behaviors-left §2).

## Audit

- Older-page trigger (`group-chat-older`) was
  press-only and swapped its label to "Loading…"
  while a page loaded. v1 is a kit `Button`
  variant ghost size sm `busy={timeline.loading}`:
  tabIndex 0 + Enter/Space at rest; busy keeps the
  label, leads it with a 12px spinner, is disabled
  (tabIndex -1, no hover/press, disabled ink).
  Geometry was also off the sm tokens (h28/px10/
  r7/12.5px vs h24/px8/r8/12px, ghost ink
  ink .68 light / .70 dark, hover ink .06).
- Group settings sheet and New group dialog had
  no Escape path at all in the root key preview
  (every other Pals dialog/menu had one). v1:
  kit `Sheet` Escape closes at once via
  `useEscapeLayer` -> `closeGroupSettings()`, no
  busy guard (the header close IconButton is the
  same unconditional `onClose`; the port guarded
  it while busy). `CreateGroupDialog` onClose
  refuses while busy/in-flight.
- Memory delete-confirm AlertDialog shape (the
  fallback slice) was not needed: the group
  pieces above were still real.

## Landed

- Older trigger paints the kit sm ghost shape;
  focusable with Enter/Space loading the older
  page through the shared `load_older_group`
  (before the first held seq); while loading it
  is inert (no focus/hover/press/key), label kept,
  12px spinner leading (`crate::spinner`, frame
  clock), disabled ink. Seeded group-chat scene
  has no `has_more`, so seeded paint is unmoved;
  no v1 ref frame for the timeline, no parity %
  claimed.
- Escape closes the group settings sheet at once
  (unconditional, v1 Sheet; a save in flight
  still settles daemon-side, Saved line lost with
  the form as in v1) and the New group dialog
  when not busy. Delete-group Escape still claims
  first when both are open (layer order). Header
  close press now matches v1 unconditional
  onClose.

## Honest deltas / owed

- Dialog focus: Sheet `focus` + `useReturnFocus`
  (focus into the sheet, return to opener) and
  CreateGroup name `autoFocus` still owed — no
  autofocus seam on these open paths yet; Escape
  works from the root preview regardless.
- Sheet scrim outside-press dismissal, glass
  paint, exit motion.
- Same-file keyboard rows still press-only:
  floating cluster toggle, hero member chips,
  message-author settings, composer stop/send,
  mention options, Continue/Stop status buttons.
- Create/settings/onboarding full model-picker
  popover, desk/receipts keys, memory
  delete-confirm AlertDialog shape, Pals v1 ref
  frames.
- Not release-ready: unsigned, no device test.

## Gates

Unit: `older_trigger_busy_never_requeues`
(Enter/Space predicate, older page queues
`before_seq` 1, busy re-press queues nothing).
fmt/clippy/test results in lane report / CI.
