# Pals group-detail member-row keys (r57 lane)

Base: `origin/main` b49f2c2 (r55 merged + report).
v1 judge: koko `a29d4c6`
(`apps/gpuix/src/pals/GroupChat.tsx` `GroupDetailPane`
read as text). Remainder taken from the r55/r56 owed
list (model-picker popover, group-detail and
desk/receipts keys); r56 `feat/pals-r56` f327784
(scope popover outside/hover/type-ahead + Pals CI
frames) is not yet merged and is not duplicated here.

## Audit

The Group Details member row was press-only: role
button + hover + `on_press`, but not focusable and
no key handler. v1's row is `role="button"`,
`tabIndex={0}`, and `onKeyDown` opens the Pal on
Enter or Space; a member who left the roster gets
no role, `tabIndex={-1}`, and no handlers. The rest
of the owed list is bigger (full model-picker
popover, desk/receipts keys, scope focus return in
r56's tail); this was the smallest complete slice.

## Landed

- Member rows for loaded Pals are focusable and
  Enter/Space opens the Pal through the same
  `open_member` path as a press (select Pal, drop
  group selection, queue `Intent::OpenPal`); other
  keys fall through. Left-member rows stay inert,
  exactly as v1. Seeded `pals-group-detail{,-dark}`
  paint unmoved (focusability paints nothing at
  rest); no v1 ref frame for the pane, so no parity
  % is claimed.

## Honest deltas / owed

- Same-file v1 keyboard rows still press-only here:
  floating cluster toggle, hero member chips,
  message-author settings, composer stop/send,
  mention options (all `tabIndex={0}` + Enter/Space
  in v1 `GroupChat.tsx`).
- Create/settings/onboarding full model-picker
  popover, desk/receipts keys, glass paint,
  older-page trigger, dialog focus/Escape.
- Pals v1 ref frames still owed (r56 put the rune
  frames in CI; capture harness has no Pals
  scenario yet).
- Not release-ready: unsigned, no device test.

## Gates

Unit: Enter/Space open, Escape/Tab/letter fall
through, key path lands the press state
(`detail_member_row_opens_on_enter_and_space`).
fmt/clippy/test results in lane report / CI.
