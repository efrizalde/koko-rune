# Pal heartbeat lane r44 — P1#6

Base `b5e628e` (origin/main), v1 judge `efrizalde/koko`
`9f61367` (v0.5.1), delta `docs/v1-9f61367-delta.md`
P1#6. Recorded from v1 text at that rev (not run):
`crates/koko-protocol/src/{pals,pal_packages}.rs`,
`packages/koko-client/src/{palHeartbeat,types}.ts` +
its test, `apps/gpuix/src/pals/{Heartbeat,PalSettings,
store}.tsx/ts`.

## Ported

- Typed model (`src/pals_rpc.rs`): `Pal.heartbeat:
  Option<PalHeartbeat>` (revision, enabled,
  interval_minutes, quiet_start/end, next_at,
  intentions, history, message, month_tokens,
  preview) with `PalIntention` / `HeartbeatRun` /
  `HeartbeatMessage` parse + `to_json` round-trip;
  absent heartbeat stays `None` (older kokod).
- `pals.heartbeat` as `PalAction::Heartbeat` (46th
  wire method): `{pal_id, revision, action}` with the
  flattened `HeartbeatAction` (configure / remember /
  forget / dismiss / later / run), mutation, answer
  folds as the fresh Pal. Revision is the held
  heartbeat revision, 0 when none (v1
  `changeHeartbeat`).
- Client logic verbatim: opt-in defaults (off, 60m,
  quiet 00:00-08:00), presets Quiet 240 / Balanced 60
  / Curious 30, `less_often` doubling capped at 1440,
  `heartbeat_card` gate (active + canonical chat +
  enabled + message in that chat), `explore_heartbeat`
  follow-up text, consent + shared-budget copy
  (100,000/month, ~3,225/day) word for word — a wrong
  default spends tokens, so defaults are v1's exactly.
- Settings UI (`src/pals_settings.rs`): Heartbeat
  rail page between Capabilities and Chat apps (v1
  order), section copy "Revisit open ideas and share
  a suggestion when it helps.", enable switch +
  consent, interval segmented + custom minutes
  (integer 15..=1440 gate), quiet-hour selects +
  "Equal hours turn quiet time off.", ideas to
  revisit with Forget, New idea + Save idea (non-blank,
  <=240, box clears only on success), preview +
  Check now (disabled unless active with no waiting
  message), month tokens + budget copy, history rows.
  Drawer adopts heartbeat on settle and on list
  re-read even without a profile-version bump
  (heartbeat moves on its own revision). Seeded
  `pal-settings-heartbeat` snap scene.
- Transfer fields: `AdoptPal.heartbeat` +
  `heartbeat_guide` sent when present (absent stays
  absent), `PeerPalsAdoptResult.heartbeat_imported`
  parsed (absent = false, older peers),
  `PALS_TRANSFER_HEARTBEAT_V1` feature string. v1's
  desktop transfer dialogs carry no heartbeat copy at
  9f61367 (checked `pals/transfer/*`): the daemon
  packs/unpacks it, consent re-gated on the new home.

## Owed / deviations, named

- Heartbeat card in the Pal chat (v1
  `HeartbeatCard`: Reply quote / Explore this / Why
  this? / Later / Dismiss / Less often) not wired in
  this lane; the gate + copy helpers it needs are
  typed and tested (`heartbeat_card`,
  `explore_heartbeat`, `less_often`).
- Quiet-hour selects cycle on press (house Select
  first slice); v1's picker popover owed.
- History stamps paint ISO date+time; v1 uses the
  locale string.
- No parity number claimed: heartbeat settings has
  no 9f61367 ref captured yet (refs lane), seeded
  scene added for it.
