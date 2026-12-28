# Pals chat-apps NumberField keys + busy spinner + problemSentence (r55 lane PALS)

Base: `origin/main` e59b61c (r54 merged). v1 judge:
koko `a29d4c6`. Remainder taken from the r53 owed
list (create/settings model-picker popover, chat-apps
busy spinner + `problemSentence` refusal copy +
NumberField arrows/Escape, memory scope popover
outside-click/focus return, group-detail and
desk/receipts keys); this lane closes the whole
chat-apps tail in `src/pals_settings.rs`.

## Landed

- NumberField keys on the guest-reply limit box
  (v1 kit `NumberField`): bare ArrowUp/Down step
  the typed value (saved value when the box does
  not parse), clamp 1..=50, paint the stepped
  value and commit at once through the same
  queue-only-on-a-move, busy-guarded `commit_limit`
  path as Enter/blur, so a step while a write is
  in flight cannot double-send. Escape reverts
  the box to the saved value and queues nothing;
  handled in key preview so the root Escape does
  not also close the drawer. Modified arrows
  (cmd/ctrl/alt/shift) are not consumed. Id and
  token boxes unchanged.
- Busy spinner (v1 kit `Spinner`, replacing the
  dim-only stand-in): the busy connection card
  paints a 14px spinner beside its status chip
  (`pal-chat-app-{slug}-busy`, status role,
  "Working"), and the add row paints one while an
  add is in flight (`pal-chat-apps-add-busy`).
  One revolution per 0.9s off the drawer clock,
  which the open drawer already polls. Seeded
  scenes hold no channel busy, so seeded paint
  does not move; no v1 ref frame for chat-apps
  exists in the parity set, so no parity % is
  claimed.
- Refusal copy is v1 `problemSentence` now, over
  the shared problem port (`rest::TaskFailure::
  sentence`): add/save-connection/save-token/
  check-tokens/remove-connection refusals paint
  "{headline}. {body}" with plain daemon words
  riding the headline and wire jargon
  (method-not-found, connection-lost, paths)
  kept detail-only, instead of the house
  "Couldn't … {raw reason}" shape.

## Honest deltas / owed

- Create/settings/onboarding full model-picker
  popover (inline provider/model/effort/account
  rows over the same catalog), memory scope
  popover outside-click/focus return,
  group-detail and desk/receipts keys.
- The structured `data.problem` still does not
  ride Pal action failures (reason string only),
  so `problemSentence` sorts from the message
  text, same as the tasks legacy arm.
- Not release-ready: unsigned, no device test.

## Gates

Unit: limit step/clamp/unparsable-from-saved,
refusal plain/method-not-found/connection-lost
sentences; existing chat-apps settle test updated
to the sentence shape. fmt/clippy/test/ohmyrust
results in lane report / CI.
