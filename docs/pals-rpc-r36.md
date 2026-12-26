# Pals RPC/data lane (r36, lane 2/12)

Base: `origin/main` 176bad9. v1 judge: koko `6b5042c`
(v0.5.0) — re-verified still latest main at lane start
(GitHub API; not moved). Delta audit:
`docs/v1-6b5042c-delta` (13bf06a).

## Slice

`src/pals_rpc.rs` only (+ the `mod` line in
`src/main.rs`): the full `pals.*` / `memory.*` /
`peer.pals.adopt` client data layer, no UI, no daemon
wiring. House style (`machines_rpc`/`storage_rpc`):
typed models parsed from `serde_json::Value`, one
`PalAction` enum (all 45 wire methods) with
`method()` / `params()` / `is_mutation()` /
`parse_outcome()`, `PalOutcome` for the settle fold.

Recorded from v1 at 6b5042c:
`crates/koko-protocol/src/{pals,pal_channels,
pal_group_conversations,pal_learning,pal_packages,
methods}.rs`, `model.rs` (`ProviderInstance`),
`schedule.rs` (`ScheduleTiming`), desktop call sites
`apps/gpuix/src/pals/{store,memory,groups}.ts`,
`channels/store.ts`, `transfer/store.ts`,
`learning/learning.ts`, and
`packages/koko-client/src/pals.ts`.

Covered:

- Core: `Pal`/`PalProfile`/`PalCapabilities`/
  `PalModel`/`PalAvatar`/`PalPreset`/`PalAttention`,
  list/open/versions/avatar-image results, limits,
  `pal_thread_ids` (sidebar filtering input),
  `Pal::activity_at` (v1 ordering stamp).
- Memory: `MemoryScope` (+ `key()`), entry
  summary/entry, scope info, search hits, type labels
  in v1 group order.
- Groups: group/member/round/message/author/notice,
  plan/step/attachment, plan act/edit params.
- Drafts + learning: draft/skill, learning
  state/run/job/outcome.
- Channels: connection, provider/status/audience/
  group-replies/guest-access/secret-state, test
  result. Tokens write-only; `SetChannelSecrets`
  Debug is redacted (tested).
- Packages/move: package/file/routine (typed
  `ScheduleTiming`, unknown kinds round-trip
  verbatim), summary/skill-info/installed, gaps,
  export/install/update/move/adopt results, origin.
- Notifications: `pals.changed`, `memory.changed`,
  `pals.groups.changed`, `pals.channels.changed`
  payloads + re-read rules in the module docs.
- Client param rules mirrored: create trims and omits
  empty description/soul and image avatars; update
  omits absent fields and image avatars
  (`UpdatePal::is_empty` = v1's no-call case); group
  send always sends mentions/mention_all/client_id,
  attachments/split_work only when set; group update
  organizer is three-state (absent / null / id);
  memory force only when true; drafts name omitted
  when empty; delete/clear always `confirm: true`;
  export include flags always sent.
- Parse tolerance: protocol serde defaults (absent
  capability switch = on, absent status = default),
  unknown enum spellings kept as `Unknown(..)`, rows
  without a usable id skipped, list answers tolerate
  a missing list (v1 client), single-object answers
  error naming the surface instead of painting empty.

## Owed (other lanes)

- Daemon wiring: run `PalAction` on the client thread,
  subscribe the four notifications (60ms coalesce on
  `pals.changed`/`pals.groups.changed`/
  `pals.channels.changed`), `supported = false` on
  method-not-found from `pals.list` /
  `pals.groups.list` / `pals.channels.list` with no
  error shown, reconnect re-reads.
- All surfaces: sidebar grid + Groups area, Pal chat,
  create/settings/detail, memory page, group chat,
  chat-apps settings, transfer dialogs, learning
  rows, onboarding.
- Avatar bytes -> image decode/cache; package
  file picker/save dialog; conflict rebase UI
  (`pals.update` version conflict, memory
  `expected_updated_at` conflict).
- Bundled-kokod pin bump to 6b5042c is lane 1's;
  until it lands a bundled daemon answers these
  methods with method-not-found, which is exactly the
  unsupported state above.

## Gate

fmt + clippy `-D warnings` + unit tests in-module
(13 tests: method table = 45 unique methods, 13
reads; params shapes; parse defaults/unknowns;
secret redaction; package round-trip). No parity
claim: no surface painted, seeded scenes untouched.
