# Daemon RPC/protocol delta: koko v1 `b482d8f` (0.3.2) -> `8e4c057` (0.4.0)

Audit only (2026-12-23). No v1 code was cloned, built, or run. Sources:
`gh api repos/efrizalde/koko/git/trees/<ref>?recursive=1` at both refs
(4689 -> 4979 blobs, 905 changed, 296 added, 6 removed), file text via
`gh api contents` for every changed file under `crates/koko-protocol/src/`
(11 files: `bin/schema`, `event`, `fork`, `mcp_gateway`, `methods`,
`model`, `move_thread`, `network`, `process`, `rpc`, `schedule`), the
changed protocol schema snapshots, daemon `rpc.rs`/`http.rs`/`ws.rs`/
`ws_lanes.rs`/`route_auth.rs`/`lib.rs`, `crates/koko-store/src/schema.rs`,
`packages/koko-client/src/types.ts`, `scripts/daemon-compatibility.ts`,
plus changelog `/tmp/koko-changelog.md` lines 1-364 daemon items.
Cross-checked against RPC strings in `~/workspace/koko-rune/src`.
Behavioural changes inside the other ~170 changed daemon files were not
exhaustively diffed; the wire definitions below are exhaustive for the
protocol crate.

## Verdict

Additive only. No method removed or renamed, no scope changed, no
existing field removed/retyped, `PROTOCOL_VERSION` stays **1**
(`crates/koko-protocol/src/lib.rs` byte-identical), `NETWORK_PROTOCOL`
and `OP_VERSION` stay 1, `DEFAULT_PORT` stays 4173. A client built
against `b482d8f` — including koko-rune as-is — can talk to a `8e4c057`
kokod. The one hard edge is data-dir downgrade (see Bundled-kokod swap).

## Methods: 439 -> 452 (+13 new, 0 removed/renamed)

Registry is `method!(Type, "name", scope, Params, Result)` in
`crates/koko-protocol/src/methods.rs`; the registry/scopes snapshots
diff by exactly these 13 additions.

| New method | Scope | Params -> Result |
|---|---|---|
| `files.search_content` | OrchestrationRead | `{project_id, query, case_sensitive?, whole_word?, limit=…, cursor?, thread_id?, root_id?, panel?}` -> `{matches:[{path,line,text,match_start,match_end}], next_cursor?, total_files, skipped_binary, skipped_large}` |
| `git.push_cancel` | OrchestrationOperate | `{thread_id, root_id?}` -> `{cancelled}` |
| `git.switch_branch` | OrchestrationOperate | `{thread_id, branch, create?}` -> `GitStatus` (refused under running threads in that checkout) |
| `peer.schedules.list` | MachineTools | `{repo?, project_name, group?, all_projects?}` -> `{schedules:[{schedule, runs, project_name}], truncated}` |
| `projects.members.cancel` | OrchestrationOperate | `{project_id, path}` -> `Empty` |
| `queue.set_paused` | OrchestrationOperate | `{thread_id, id, paused}` -> `Empty` |
| `threads.aside` | OrchestrationOperate | `{thread_id, question}` -> `{answer, through_seq, running}` (`/btw` side question) |
| `threads.goal.get` | OrchestrationRead | `ThreadsInterruptParams` (`{thread_id}`) -> `Option<ThreadGoal>` |
| `threads.goal.set` | OrchestrationOperate | `{thread_id, text, paused?, expected_revision?}` -> `ThreadGoal{text, paused, revision, updated_at}` |
| `threads.goal.clear` | OrchestrationOperate | `{thread_id, expected_revision?}` -> `Empty` |
| `threads.prewarm` | OrchestrationOperate | `{thread_id, pin_account, project_id?, provider, model?, effort?, permission_mode?, use_worktree?, base_branch?}` -> `{prewarmed, reason?}` |
| `threads.prewarm_cancel` | OrchestrationOperate | `{thread_id}` -> `{released}` |
| `threads.suggest_replies` | OrchestrationOperate | `{thread_id, provider, model, excerpt, lowercase?}` -> `Vec<String>` |

Only changed registry entry: `github.actions.action` result
`Empty` -> `ActionsActionResult{run_id?}` (additive; old clients
ignoring the result are unaffected).

## Envelope / handshake

- `RpcRequest` gains optional `command_id: Option<String>`
  (16-64 chars `[A-Za-z0-9_-]`), skipped when absent; a request
  without it still parses (explicit test in `rpc.rs`). Mutating
  methods (not in new `READ_METHODS`/`NON_LEDGERED_METHODS`, not
  `peer.*`) carrying one run at most once per caller; a resend
  replays the original outcome (daemon `command_ledger` table).
  Clients that never send it (koko-rune today) keep old semantics —
  no exactly-once protection, but nothing breaks.
- New error codes: `OUTCOME_UNKNOWN = -32016`,
  `ALREADY_RESOLVED = -32017` (approval/question already answered
  by someone else); both map to `ProblemKind::Conflict`. All other
  codes unchanged.
- `daemon.info` shape unchanged (`DaemonInfo` untouched);
  `protocol_version` still 1, so koko-rune's `PROTOCOL_VERSION = 1`
  probe in `src/bundle.rs`/`src/daemon.rs` passes unchanged.
  `features` gains 10 strings (below); unknown features are already
  ignorable.
- New feature flags in `DaemonInfo.features`:
  `commands.idempotency.v1`, `thread.aside.v1`,
  `thread.suggest_replies.v1`, `thread.goal.v1`, `queue.pause.v1`,
  `files.search_content.v1`, `projects.roots.locate.v1`,
  `git.push_cancel.v1`, `git.switch_branch.v1`, `schedules.list.v1`.
  None removed/renamed. (Prewarm has no feature flag; it is gated by
  the `background.prewarm_first_turn` setting, default on.)
- `scripts/daemon-compatibility.ts`: schema-change no longer forces
  a coordinated restart (`requires_coordinated_restart: false`);
  new desktops check target protocol directly.

## Changed payloads (existing types)

Every change is an added optional/`#[serde(default)]` field, except
the two settings booleans noted. Nothing removed or retyped
(37 changed types in the protocol crate, 25 new types, 0 removed).

- Params: `ActionsActionParams.head_sha?`, `ActionsRunParams.head_sha?`,
  `ActionsLogParams.run_id?`, `EventsSubscribeParams.shared_live_tool_output_deltas?`
  (opt-in grouping of live `tool_call_output_delta` frames),
  `GitPathsParams.patch?`, `ProjectsMembersRetryParams.shallow`
  (default false), `ThreadsUpdateParams.promote_side_chat` (default false).
  `projects.roots.apply` params unchanged on the wire, but semantics
  changed: a kept folder id with a different path is now Locate
  (repoint), gated by `projects.roots.locate.v1`.
- Results/rows: `ThreadsGetResult.goal?` (default null; older-page
  reads also carry null), `Thread.last_turn_attention?`
  (`"silent"|"notify"`), `QueuedMessage.paused`, `GitStatus.missing`,
  `GitPushResult.cancelled`, `FileEntry.modified_at?`,
  `PendingMember.progress?` (`CloneProgress{phase, percent, bytes_done?, bytes_per_sec?}`),
  `DaemonDrainBlocker.devices`, `CursorSetupStatus.progress_message?`,
  `PreviewProbeResult.favicon?`, `ProviderPumpHealth` +8 ingress/
  quarantine counters, `MachineUsageStatus`/`PeerUsageSnapshot`/
  `UsageSummaryResult.unreadable_turns`, `UsageRow`/`UsageDetailRow.partial_turns`,
  `UsageRow.cache_saved_usd?`, `UsageLimit.resets_text?`,
  `McpGatewayServer.keep_running`, `McpGatewayServerStatus.stopped_idle`,
  `PeerForkParams.goal?`, `PeerMoveCommitParams.goal?`.
- `Usage` +5 subset counters (all default 0, skipped when 0):
  `reasoning_tokens` (inside `output_tokens`), `other_input_tokens`,
  `other_output_tokens`, `other_cache_read_tokens`,
  `other_cache_write_tokens` (subsets of totals, never additions).
- `PermissionRequestInput` +`list_name?`, `app_icon?`, `step?`, `steps?`.
- Enum variants added: `HelperTextFeature::ThreadAsides`,
  `LimitsStale::NetworkEdge`, new `TurnAttentionPolicy{silent,notify}`.
- Settings: `Settings.notifications_needs_you_only: bool` (default
  false) and `BackgroundSettings.prewarm_first_turn: bool` (default
  true) are non-optional on the wire but both structs are
  `#[serde(default)]`, and `settings.get` always returns them.
  koko-rune round-trips the whole settings JSON doc on
  `settings.update`, so they survive; a client constructing a
  settings doc from scratch would get defaults, not an error.
- `EventNotification.additional_subscription_ids` (default empty,
  only for opted-in grouped deltas).

## Events / notifications

- No notification method added/removed/renamed (dotted-string diff
  over protocol + daemon rpc/ws + client types: 23 new strings, all
  the 13 methods + 10 feature flags; 0 removed). `event`,
  `events.ready`, `events.lagged`, `notes.changed`,
  `settings.changed`, `schedules.changed`, `tasks.items.changed`,
  `terminal.output/exited/activity` all still emitted.
- New `EventPayload` kinds (tag `kind`, snake_case):
  `thread_goal_updated{goal?}`, `turn_context_changed{permission_mode?,
  previous_permission_mode?, branch?, previous_branch?}`,
  `outside_edits_detected{edits:{files, folders, more_folders}}`.
  `turn_failed` gains optional `usage` + `cost_usd` (failed turn
  reports tokens spent; absent = nothing reported, no invented zero).
- New `TranscriptEntry` roles: `outside_edits_detected`,
  `context_changed`, `agent_updated`; `turn_summary` gains
  `partial` (default false). koko-rune's `fold_entries` ignores
  unknown roles (`_ => {}`), so these render as nothing until ported
  — degraded, not broken. Same for the new event kinds: rune only
  refreshes lists for its known kinds and marks the open transcript
  dirty, so goal/context/outside-edit changes still repaint.
- Changelog `[daemon] fix(events): publish events in numbered order`
  (#1584) is a delivery-ordering fix, no wire change; rune's
  `seq > last_seq` handling is compatible either way.

## HTTP surface

- One new route: `GET /threads/{id}/diff-blob` (Bearer READ;
  `OPTIONS` preflight public), query `{rev, path, repo?, meta?}`,
  exposes `x-blob-oid`/`x-blob-size`. No route removed.
- `/health` unchanged (plain `ok`, or HMAC readiness report with
  `?challenge=`). `/ws` upgrade + `Authorization: Bearer <token>`
  unchanged (`auth.rs`, `discovery.rs` byte-identical).
- Small-JSON routes (`/pair`, `/pair/claim`,
  `/threads/{id}/snapshot`) now capped at 16 KiB body (413 past
  that, before auth); `/assets` explicitly budgeted at the existing
  `MAX_ASSET_BYTES`. koko-rune only uses `POST /assets`, unaffected.

## Bundled-kokod swap (data dir / port / token / health)

- `crates/koko/src/bin/kokod.rs`, `crates/koko-daemon/src/config.rs`,
  `discovery.rs`, `auth.rs` are **byte-identical** at both refs:
  same CLI (`--port 0 --bind 127.0.0.1 --data-dir <own>
  --desktop-startup-id <id>` as spawned by `src/bundle.rs`), same
  default `~/.koko` (never used by rune), same `daemon.token` /
  `daemon.port` / `daemon.listen` / `desktop.port` files, same
  token generation, same `/ws` + Bearer + `daemon.info`
  protocol-version health probe. Nothing in the swap mechanics
  needs to change; only the pin (`KOKOD_PIN` in `src/bundle.rs`
  and the CI build rev) moves.
- Store schema: 60 -> 65 migrations (+`command_ledger`,
  `threads.last_turn_attention` with backfill, `turn_usage`
  reasoning/other/partial columns, `thread_goals`,
  `provider_event_quarantine`), applied atomically with the
  `user_version` bump (#1349). Forward migration of an existing
  `KokoRune/data` is automatic on first start of the new kokod.
- **One-way door:** once the new kokod migrates the data dir, the
  old `b482d8f` kokod refuses to open it (`schema {version} > known`
  guard, present in both). Rolling back the bundled binary after
  first run needs a data-dir backup or a fresh dir. New persisted
  event kinds would also be unparseable by the old build.
- Reuse caveat (existing behaviour, unchanged): `bundle::ensure`
  reuses any healthy daemon already serving the data dir, and the
  probe only checks `protocol_version == 1`, which both builds
  satisfy — so after an app upgrade, a still-running old kokod
  keeps serving until it exits; the new binary takes over on the
  next cold start (and migrates then).
- Spawn-env hardening (`process.rs`, #1512): provider children get
  `KOKO_*`/`DYLD_*`/`NODE_OPTIONS`/`LD_PRELOAD`/`LD_AUDIT` stripped
  case-insensitively except an allowlist. Internal to the daemon;
  rune's own env scrubbing on spawn is unaffected.

## koko-rune client cross-check

- All 59 registry methods rune sends (grep of dotted strings in
  `src/`, incl. `daemon.info`, `events.subscribe`, `threads.*`,
  `network.*`, `terminals.*`, `tasks.items.*`, `settings.*`,
  `git.*`, `github.*`, `files.*`, `notes.*`, `projects.*`,
  `providers.list`, `queue.add`, `schedules.*`, `spaces.*`,
  `approvals.respond`) exist unchanged in the new registry with the
  same scopes and param/result types. None of the 13 new methods
  is called yet.
- Notifications rune handles (`event`, `events.ready/lagged`,
  `notes/settings/schedules/tasks.items.changed`,
  `terminal.output/exited/activity`) all still exist.
- `threads.rename`, `machines.what_is_this`, `tailscale.download`
  in rune are UI intent strings, not RPC methods in either version.
- Optional adoption, not required for the swap: mint `command_id`
  on mutating calls (exactly-once on resend; handle `-32016`),
  treat `-32017` on `approvals.respond` as settled, render the 3
  new transcript roles / goal state, use `threads.prewarm` while
  composing, `queue.set_paused`, `git.switch_branch`/`push_cancel`,
  `files.search_content`, `last_turn_attention` grouping,
  `notifications_needs_you_only` + `prewarm_first_turn` settings rows.

## Changelog daemon items (lines 1-364) mapped to wire impact

Wire-visible: prewarm #1501, goal #1000, queue pause (0.3.9-era
`queue.set_paused`), aside/suggest-replies (`/btw`), clone
progress/cancel/shallow #1293, git switch guard #1479, events
numbered order #1584, failed-turn usage #1476, diagnostics ingress
counters #1533, schedules read-only list #1475
(`peer.schedules.list`), small-JSON body budget #1330, atomic
migrations #1349, spawn-env strip #1512. Everything else in the
daemon/store lines (usage accounting, account/session reliability,
delegation, compaction, network Retry-After, terminal exit marking,
plan-mode tool refusal, drain naming) is daemon-internal with no
protocol-definition change found.
