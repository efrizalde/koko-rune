# r44 Pals always-send (v1 9f61367 delta P1#1)

Judge: v1 `9f61367`, delta `docs/v1-9f61367-delta.md` P1#1,
client text read at that rev (`steering.ts` `palQueueNote`,
`ComposerTray.tsx`, `Composer.tsx`, daemon `pal_join.rs`);
v1 code not run locally.

## Landed

- No-model gate removed: `can_send`/`send` no longer block
  a Pal without an explicit model, composer placeholder/
  opacity no longer read "Select a model above to wake
  <Pal> up…", empty hero drops the model-guide card
  (name/status only), detail model strip reads
  "Computer default". The daemon runs such a Pal on the
  computer default.
- `pals.queue.join.v1` read from daemon Info into
  `features.pal_queue_join_supported`. With it, a Pal
  composer always reads `Message <Pal>…` (running or
  approval-waiting included); without it the old
  follow-up/approval wording stays for older kokod.
- Queued Pal rows carry the v1 wait reason
  (`features::pal_queue_note`, exact copy): joining
  providers say nothing, cursor/grok-build/non-steerable/
  antigravity <1.5 read `<Pal> reads this next`,
  awaiting-approval reads `Answer above and <Pal> reads
  this`. Paused/blocked reasons still win the row meta.
  Joining Pal queue drops the "Queued" heading.
- `can_steer` gains `grok-build` (v1 `STEERABLE`).
- Running Pal follow-up already queued via `queue.add`
  (never steer); the daemon now joins it into the
  running turn from the queue — no client steer added.

## Not in this lane

- Create flow still requires an explicit model pick
  (`submit_create`); only the chat/send gate for an
  existing no-model Pal is removed.
- `send_busy` single-flight still holds a second send
  until the first settles (settle bookkeeping is
  single-slot); v1 queues behind a starting send.
- Join support reads this computer's daemon features;
  a Pal on a remote machine uses the local flag.
- Seeded `pal-chat-needs-model` scene now paints the
  ungated hero/composer; refs recapture owed at 9f61367.
