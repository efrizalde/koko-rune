# Transcript lane 040 — v1 8e4c057 delta #1587/#1590/#1549/#1490/#1509

Base: main `a44550a`. Delta source: `docs/v1-8e4c057-desktop-delta.md`
(untracked audit in the main checkout) + RPC shapes verified against
v1 `8e4c057` protocol (`crates/koko-protocol/src/methods.rs`,
`event.rs`, `model.rs`) and `packages/koko-client/src/snooze.ts` /
`apps/gpuix/src/nav/Palette.tsx` via `gh api` (read-only, no clone).

## What is real (live daemon paths)

- **#1587 Steered** — composer send into a running thread goes out as
  `threads.steer {id, thread_id, message}` (client uuid-shaped id);
  idle/new threads still `threads.send`/`threads.create`. The daemon's
  `message_steered` event folds into state: the matching user bubble
  (by message id, text fallback) gains the "Steered" label, and the id
  is kept across `threads.get` refetches. A `steered` flag on a
  projected user entry is also honoured.
- **#1590 Checklist** — shared plan parser (`transcript::parse_plan`):
  Claude `TodoWrite` todos, Codex `update_plan` steps, markdown
  `- [x]` checklists in assistant text; folded from both assistant
  tool parts and real `tool_call` transcript entries. Strip above the
  composer while the latest turn's plan has 2+ steps and has been
  touched: progress ring + current step + `2/5`, press expands to all
  steps (scrolls past ~7 rows). An open approval/question card takes
  its place. Leaves when a later turn carries no plan.
- **#1549 Reconnect shield** — banner pill deleted. Full-window
  overlay under the titlebar (drag/window buttons stay live) while
  reconnecting/failed: clicks block immediately, scrim + centred card
  paint after 300ms (poll-driven), card swaps spinner+"Reconnecting
  to {machine}…" ↔ reason+Reconnect in place. First-connection
  Welcome (onboarding up while connecting) gets click-block only.
- **#1490 Palette snooze/wake** — one Suggested row beside Settle
  thread: moon glyph + `Ctrl Shift Z` caps snoozing, alarm glyph +
  no caps waking, flipping on the open thread's snoozed state
  (daemon `snoozed_until`/`snoozed_indefinitely` now fold from
  `threads.list`); no row on new-chat, running threads keep it.
  `Ctrl+Shift+Z` chord matches. Preset dialog is v1's list
  (30 minutes / 1 hour / 2 hours / Tomorrow morning / Next week /
  Indefinitely) and is live: `threads.update {snoozed_until}` /
  `{snooze_indefinitely: true}`, wake sends v1's WAKE_PATCH
  (`snoozed_until: null, snooze_indefinitely: false`). Optimistic
  flag rolls back on daemon error. Snoozing advances to the next
  active thread, wrapping.
- **#1509 Settled disclosure** — Projects view: settled threads hide
  behind a "Settled" disclosure row (chevron + count) per project;
  press expands under the row. Filtering or a settled selection
  paints them inline. (Activity already said Settled.)

## Seeded / owed, honestly

- Snap scenes `transcript-checklist{,-dark}`,
  `transcript-checklist-open`, `transcript-steered{,-dark}`,
  `reconnect-shield{,-dark}` are seeded fixtures (no v1 ref PNG for
  these surfaces, no Δ8 claimed); `sidebar-reconnecting` now paints
  the shield.
- Snooze "Tomorrow morning"/"Next week" resolve 9am **UTC** — this
  build has no local-timezone source yet; v1 computes local 9am.
- Checklist: queued-message-above-strip and opens-on-current-step
  scroll offset not modelled (no queue surface in the composer yet);
  daemon-side `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` is a bundled-kokod
  pin change, not done here.
- Shield: 150ms scrim-out fade not modelled (instant out); web-view
  dim/cutout N/A (no web views); focus-to-card is the Reconnect
  button only.
- Steered label position/typography is from the delta text, not a
  v1 ref capture.
