# Protocol fields — r62 lane (behaviors-r60 item 9)

Base main `dde819c`, pin `e8bec33` (v0.5.4; the
fcd3d08..e8bec33 delta is version strings only,
`docs/refs-e8bec33.md`). Audit first: the headline
slice 6.2-6.4 work already landed in r61
(`docs/comp-proto-r61.md`), verified in tree, not
redone:

- **`events.lagged`** — local socket and each
  per-machine relay socket store their
  `events.subscribe` id; a lag naming that socket
  resyncs it alone (local: re-subscribe from
  `last_seq`; relay: drop + refetch that machine's
  lists, which re-subscribes), a lag naming another
  or a gone subscription does nothing, unnamed
  (older daemon) keeps the all-resync + lists
  refresh. The only `events.subscribe` sites are
  bootstrap, the local lagged resync, and
  `fetch_remote_lists`; all three store the id.
- **`snooze_client_now`** — the only
  `threads.update` snooze sender is
  `PaletteCall::Snooze` (preset + custom, via
  `rest::snooze_at`, which stamps `client_now` from
  the same `now` the deadline was computed on);
  indefinite and Wake send none. No other
  `snoozed_until` writer exists in `src/`.
- **`skills_only`** — the only `skills.list`
  sender is the `$`/`/` picker
  (`skill_text::Call::List`), which sends
  `include_other_agents: true, skills_only: true`
  (v1 `skillsOnly = !mention`). Rune has no `@`
  skills/connected-app mention picker sending
  `skills.list`, and Settings → Skills sends no
  RPC yet, so no `skills_only: false` sender exists
  to fix.

## Landed this lane

Exact lagged decode (v1 compares subscription ids
as strings): `lagged_named` in `src/daemon.rs`
shared by the local and relay handlers — absent or
null `subscription_id` is unnamed (older daemon,
resync all), a string names exactly that one
(empty names a gone one, not all), any other JSON
type names a gone one. Before, empty/non-string
decoded as unnamed and resynced everything, and
ids were trimmed on store and on decode.
`subscription_id_of` now stores the id as-is
(empty/non-string still stores nothing).

Tests (decode/encode): lagged decode table +
exact id store in `daemon.rs`, indefinite snooze
drops a stray clock reading, exact `skills.list`
params in `skill_text.rs`. Existing r61 tests for
named-only resync, timed snooze encode, and
skills-only flags kept.

## Left

- Snooze Undo toast (v1 sends no clock reading on
  Undo; Rune has no Undo yet — `docs/proj-r52.md`).
- Settings → Skills is static rows; when it reads
  `skills.list` it must send the full catalog
  shape (`skills_only: false`), not the picker one.
- A named local lag resyncs by cursor replay only
  (no lists refresh); if the daemon's retained
  window ever drops past `last_seq`, that gap is
  silent — v1 resync semantics assumed.
- Not release-ready: unsigned, no device test.
