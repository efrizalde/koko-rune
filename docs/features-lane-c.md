# Lane C missing features (pair / usage / btw / goal / prompt links / migrate / quiet-hours)

Recorded from v1 `12f9ba8` (0.4.1) via `gh api contents`:
`apps/gpuix/src/{aside/{store,AsideStack}, dialogs/Goal,
nav/{Migrate,migrate,actions}, settings/{Notifications,
PairedDevices}, environments/Dialogs, usage/UsagePage,
pulls/{follow,followModel}, transcript/promptLinkOpen}`,
`packages/koko-client/src/{promptLinks,types}.ts`; delta
audits `docs/v1-8e4c057-desktop-delta.md` +
`docs/v1-12f9ba8-delta.md`. Bundled kokod is pinned
`8e4c057`, which carries `threads.aside`,
`threads.goal.*`, `access.pairing.create` and
`notifications_needs_you_only`. No fake success anywhere:
offline settles named, transport loss settles
connection-lost (`feature_in_flight`), errors paint on
their surface.

## What landed

- **Pair dialog** (Settings > Paired devices > Pair a
  device): v1 role segmented (Viewer/Agent/Operator/Admin
  with scope hints), elevated-approval switch gating
  Operator/Admin, token expiry select, then live
  `access.pairing.create {role, allow_elevated?,
  expires_in_secs?}`. Invitation state paints the
  six-digit code split 3/3, single-use expiry, approval
  note when the daemon requires it, and the suggested
  non-loopback connection address (editable). Change
  access returns to the form. Owed: QR tile (no QR
  encoder in shipped deps; code+address is the same
  invitation), exposure/Tailscale section inside the
  dialog, masking.
- **Usage page** (rail chart): live `usage.summary
  {since?, group_by, pooled, split_by_provider,
  api_equivalent}` with v1 periods (24h/7d/30d/all) and
  groups (Agent/Model/Project/Day), totals (cost, turns,
  tokens, input/output/cached, cache savings $), unreadable
  -turns line, per-row turns/input/output/cached/tokens/
  cost (+est. marker, per-row cache savings), loading/
  empty/error-with-last-totals states, Refresh. Owed:
  Limits tab (`usage.limits` pooled cards), activity
  chart, plan-value/pricing dialogs, provider filter.
- **/btw** (#1253): composer `/btw <question>` (repeated
  `/btw` on the same line collapses, v1 parseAside) asks
  `threads.aside {thread_id, question}`; cards stack above
  the composer (max 3/thread, oldest dropped), asking/
  answered (+still-running note)/failed states, dismiss
  drops a late answer. Nothing reaches agent/transcript.
  Bare `/btw` and no-thread name themselves, draft kept.
- **Thread goal** (#1000/#1568): goal chip in the composer
  strip (flag + text/paused), editor dialog (440, v1 copy,
  2000-char cap with token estimate, Clear/Pause/Resume/
  Save, save waits for `threads.goal.get` load, revision-
  guarded `threads.goal.set/clear`), `/goal` opens the
  editor seeded with the current goal, `/goal <text>`
  saves directly when the revision is known. Goal loads
  once per open thread.
- **Prompt links** (#1186/#1432/#1245): `koko://prompt`
  parse/build exactly as v1 `promptLinks.ts` (invisible/
  tag characters stripped+counted, 8000 cap, repo/
  provider/model/pr params, permission/branch/worktree
  ignored). Opens as a prefilled new-chat draft, never
  sent: from process argv (deep link), from pasting a
  link into the composer; unknown repo/provider named in
  the notice pill. "Copy prompt link" in the composer
  strip copies a link for the current draft. Owed: OS
  protocol-handler registration in the installer,
  thread-carrying links.
- **Migrate thread** (#1551): "Migrate…" in the composer
  strip opens the v1 dialog (448, archive-original ticked
  by default, name/folder search, middle-truncated paths,
  pick-to-start). Live sequence in the daemon client:
  `threads.create` in the target project on the same
  agent/model/effort/permission/title seeded with
  `migrationSeed` framing + folded transcript, then
  `threads.archive` the original when ticked; a refused
  archive is named in the notice, the new thread runs
  either way. Project `path` now folds from
  `projects.list`. Owed: thread context-menu entry (no
  menu surface yet), Undo toast, Coordinator/child hiding
  (child rows already hidden from lists), transcript
  refetch when the open transcript is stale.
- **Notifications quiet-hours** (#1466/#1480): "Only when
  a thread needs you" switch round-trips
  `notifications_needs_you_only` in the settings document
  (terminal_notifications now round-trips too); Pull
  requests section with Follow-new, Quiet hours switch,
  whole-hour Quiet from/until pickers (equal hours named),
  and the 7 per-event switches. Local prefs persist to
  `<app root>/notify-prefs.json` (v1 device-local keys),
  loaded live only, save failures named in the pane.
  Owed: the pull-follow poller itself consuming
  quiet-hours/event prefs (no followed-PR engine in Rune
  yet), spoken-status/badge/OS-notification rows.

## Gate

Unit tests: parse_aside/goal-command/prompt-link
round-trip+cleaning/migrate seed+path/quiet window/prefs
parse/usage parse+format/since/pair invitation/aside
cap+settle/RPC shapes (`src/features.rs`), composer
slash-command intercept + prompt-link paste + usage/
goal/migrate dialog paint (`src/main.rs` tests).
Fake-daemon frame test for feature calls in
`src/daemon.rs`. No seeded scene changes, so no Δ8 is
claimed for these surfaces; judged by eye against the v1
layouts recorded above.
