# Behavior lane r40 A — Plan/Debug interaction modes (#111)

Base `885522e` (origin/main), v1 judge `efrizalde/koko`
`6b5042c` (v0.5.0). Audit source: behaviors-left audit
2026-12-26 vs `6b5042c` §4 — "Plan/Debug interaction
modes missing — no picker for new chat, no
per-thread/per-turn persist, no
`turn_started.interaction_mode` history marker".
Re-verified at `885522e`: no `interaction` anywhere in
`src/`; the strip's chat glyph (v1's bare icon-only
picker chip at rest) painted inert, a Plan thread from
another client ran invisibly, and rune could neither
start nor switch a thread's mode. Picked as the biggest
§4 composer gap that lands whole with a real daemon
write; transcript marker left to the parallel
transcript lane, queue tray already carries
move/merge/pause/steer/remove writes.

## v1 record (6b5042c, read via `gh api`)

- `InteractionMode = "default" | "plan" | "debug"`
  (`packages/koko-client/src/types.ts`): plan inspects
  and proposes without mutating, debug is evidence-first,
  default is today's behavior. Persisted per thread
  (`Thread.interaction_mode`, absent = default); a send
  may override for one turn
  (`ThreadsSendParams.interaction_mode`).
- Picker (`apps/gpuix/src/composer/InteractionPicker.tsx`):
  bare icon-only chip in the footer left cluster
  (message / list-todo / bug-01 glyphs, link-ink off
  Default, tooltip "{label} mode"), 416px menu, 44px
  two-line rows Default/Plan/Debug with descriptions
  verbatim below, check on the current mode, picking the
  current mode is a no-op. Hidden for task runs, the
  Coordinator, and Pal chat-only composer.
- New chat: pick lives in the draft
  (`DraftChoices.interactionMode`) and rides
  `threads.create` `interaction_mode` (first message
  already runs in it). Existing thread: pick writes
  `threads.update { thread_id, interaction_mode }`
  (`setThreadInteractionMode`), the thread row carries
  it back; failure toasts with retry.
- Queue/steer params carry no interaction field.

## Landed (feat/behavA-r40)

- Daemon layer (`src/daemon.rs`): `ThreadRow` parses
  wire `interaction_mode` (absent = empty = Default);
  `SendRequest.interaction_mode` rides `threads.create`
  and an idle `threads.send` (per-turn override shape),
  omitted when unset and never on `queue.add`/
  `threads.steer`; new `Command::SetInteraction` /
  `Event::InteractionSettled` mirror the permission
  switch exactly, including the connection-lost settle
  ("switch may not have applied", never faked).
- Composer (`src/main.rs`): the strip glyph is now the
  picker — `interaction-picker` key (v1 testId),
  mode glyph, accent ink off Default, painted on the
  new-chat surface too (the 6b5042c draft ref shows it;
  rune hid it). Menu `interaction-menu`, rows
  `interaction-{default,plan,debug}`, v1 labels +
  descriptions verbatim, check mark, anchored above
  the chip (centred new-chat / bottom thread anchors
  are approximations of v1's popover, named).
- Picks: new chat = draft pick (`draft_interaction`,
  kept apart so visiting a Plan thread never leaks
  into the next new chat), local until create, and the
  create send carries it — Default omits the field so
  an older daemon sees no unknown field (v1 sends
  `"default"` explicitly; absent means default on the
  wire, so behavior matches). Inside a live thread the
  pick is optimistic through the existing single-flight
  pick machinery: busy until settle, send waits, error
  or no-client rolls back with the failure named
  ("Interaction mode switch failed: …" / "Not connected
  to kokod — switch not applied."). Seeded rows carry
  no daemon id, so a seeded pick stays local to the
  scene and sends nothing — the same honest local leg
  as permission; nothing is faked as persisted.
- Adoption: selecting a thread names the chip from its
  row; a list refresh adopts a daemon-side change
  (e.g. plan approved) unless a pick is in flight or
  the new-chat draft is facing. Unknown wire words read
  as Default, never a guessed Plan/Debug.
- Pal chat keeps no picker (chat-only return before
  the strip, as v1). No parity number claimed: the
  resting Default glyph is the ref's own strip icon,
  now pressable and also on new chat; menu/open and
  Plan/Debug glyphs have no 6b5042c reference frame.

## Still owed

- Transcript `turn_started.interaction_mode` history
  marker + `interaction_mode_changed` (plan approved)
  rendering — parallel transcript lane's surface.
- Per-turn override UI distinct from the persisted
  pick (daemon shape landed, composer does not send
  it: the pick persists first, as v1's picker does).
- Coordinator/task-run exclusion is by construction
  (no such composer in rune yet); menu Escape/outside
  close and tooltip share the permission menu's owed
  legs; draft pick does not persist across restarts
  (v1 draft store does).
- Live-daemon `threads.update` exercise + device test;
  unsigned, not release-ready.

## Gate

Tests: `interaction_mode_pick_writes_and_create_carries_it`
(wire-word mapping, no-client refuse + rollback, live
`threads.update` command, error rollback named, ok
settle, draft isolation, create carries `plan`);
daemon `send_call` shapes (create carries, default
omits, queue omits); fake-session `SetInteraction`
settle; lists row + select adoption in
`daemon_lists_replace_seed_and_clamp_selection`.
fmt + clippy `--all-targets -D warnings` + workspace
tests + ohmyrust audit — results in the lane report.
