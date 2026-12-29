# r61 lane 4 — Pal consultation row + participants

Base `feat/pin-fcd3d08` (032b233), v1 pin
`fcd3d085dfb9362fca12b9713cb0e4eb4f1eea8f` read as text
(delta diff only; v1 never cloned/built/run).

## Ported

- `src/pal_consult.rs` (new): `Consultation` /
  `ToolActivity` / `Status` decode from `threads.get`
  role `pal_consultation` entries (snapshot name/avatar/
  hue, lane thread, duration, tools) and the live
  `pal_mention_sent` / `pal_consultation_started` /
  `_delta` (text append + tool upsert by id) /
  `_completed` fold (stopped keeps partial text, tools
  replaced only when sent), mirroring v1 client
  `applyEvent`. Daemon posts the raw events for the open
  thread; the 500ms transcript refetch reconciles.
- Row paint per v1 `PalConsultationRow.tsx` (404 lines):
  2px left rule (failed red 55%, running accent 65%,
  settled border), pt10/pb14/pl12, gap 6; header avatar
  22 (live Pal else snapshot, details press when live),
  name 14/600, `Pal` chip h18 r9 wash 6%, clock META
  muted 55%; running status (active tool summary else
  `Working…`) + Stop/`Stopping…`; expandable
  `Used N tool(s)` panel (check green / alert red /
  hammer muted, 1px rule); full-width markdown prose,
  never a bubble; failed alert row + secondary Retry;
  stopped line + ghost Retry; settled Reply / Copy /
  overflow menu (View Pal details, Retry when completed,
  Copy) with v1 icon-motion poses on hover
  (threadActions pop 1.12, settings gear-turn 45°,
  regenerate spin-ccw, copyMessage nudge; reduced
  motion rests).
- `threads.pal.stop` / `threads.pal.retry` via a new
  daemon command; settle clears Stopping/Retrying, a
  refusal notices. Reply/Mention inserts `@Name ` into
  the draft and queues the structured pick
  (`Ui::pending_mentions`, reply-to consultation) for
  the composer lane's chip + `pal_mentions` send.
- Participants: `threadPalParticipants` dedupe (first
  order, active, count, lastAt) over turn consultations;
  header stack leads the right cluster on regular
  threads (3× 18px avatars in 21px frame-ringed slots
  stepping 15, `+N` disc, h26 r13 hover, aria summary);
  popover minWidth 280 align-end: primary provider row
  (mark 16, name 13/500, model 11 muted 70%, `Primary`
  chip), separator, contributor rows (avatar 22, active
  accent dot, name/description-or-Deleted, Mention +
  Details when live).
- Pal-only turns (mentions/consultations, no primary
  work) never paint the working header (v1 rule).
- Seeded scenes `pal-consultations`,
  `pal-consultations-dark` (tools expanded),
  `pal-participants` (popover open) from the v1
  pal-consultations fixture content. No v1 reference
  frame exists for these yet — regression snaps, not a
  parity claim.

## Gaps

- Composer Pal-mention chips + `pal_mentions` /
  `reply_to_consultation_id` send wiring is the
  composer lane; this lane queues the structured pick
  and inserts the `@Name` draft text only.
- Overflow menu paints inline under the action row
  (expands the row) instead of as a floating popover;
  participants popover anchors by fixed right offset
  from the window edge, not measured trigger geometry.
- Working glyph is a breathing accent disc, not v1's
  `WorkingGlyph` artwork; tool panel collapse has no
  height animation; menu/popover have no outside-press
  or Escape close (trigger toggles, actions close).
- Snapshot avatar for a deleted Pal with an uploaded
  image paints the hue initial until bytes land (same
  fallback as the card avatar).
- Not device-tested; no parity number claimed.
