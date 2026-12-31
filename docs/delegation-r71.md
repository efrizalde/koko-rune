# r71 delegation idle-compaction silence + verbatim approval line (judge koko 4dcaca7 v0.5.8)

Base `5c0401f`. v1 read at `4dcaca7` via `gh api`:
desktop `shell/agentToasts.ts`, `shell/waitingLine.ts`,
client `compaction.ts` (`IdleCompactionTurns`), and
`tests/idle-compaction.test.mjs` (its `turn_completed`
fixture carries no `quiet`, so the port's `quiet` gate
never silenced these turns). Closes the named gap in
`src/agent_toasts.rs` ("idle compactions are not
distinguished") and r70's owed plain-approval fallback.

## Fixed

- **Idle compactions stay silent** (`src/agent_toasts.rs`):
  `idle_compaction_started` now parses to
  `Raw::IdleCompaction { started: true }` and the turn id
  is remembered in `Toasts` (insertion order, capped at
  64, oldest evicted — v1's `Set` exactly). A
  `turn_completed`/`turn_failed` notice for a remembered
  turn announces nothing and forgets it, checked before
  the known/prefs/replay gates as v1 calls `silent()`
  first. Before this, a finished idle compaction toasted
  "Finished working" (or its reply quote) and a failed
  one toasted the failure, where v1 leaves only the
  thread's notice row. A quiet/interrupted completion,
  which never becomes a notice, still folds as
  `started: false` so the turn is forgotten exactly as
  v1 `silent()` deletes it. The daemon's parse gate now
  forwards `idle_compaction_started` (and quiet/
  interrupted completions) to the toast fold; both are
  no-ops beyond the bookkeeping.
- **Plain approval verbatim** (`blocked_body`): the
  fallback now prints `Needs approval: {summary}`
  untrimmed and never substitutes the tool name for an
  empty summary, matching v1 `waitingLine`'s last line.
- Test: `idle_compaction_turns_stay_silent` — started →
  silent completion (no done wait pending), forgotten
  after ending, failed idle compaction silent even with
  gates closed, verbatim/untrimmed/empty summary lines;
  `parse_kinds_and_bodies` updated for the quiet/
  interrupted fold.

## Verification

- `cargo fmt` applied to the touched file. Targeted
  test/clippy and ohmyrust audit results recorded in
  the lane return; CI full gates on the pushed branch.
  No parity number claimed; no seeded scene covers
  these states. Not release-ready: unsigned, no
  device test.

## Owed

- Warning-notice paint for the waiting-to-start line
  (r68; transcript lane).
- Problem-row fix buttons (r67).
- Unread-mark suppression for idle compactions (v1
  `nav/live.ts` + `remoteLive.ts` run their own
  `IdleCompactionTurns`); this lane silenced only the
  toast/OS-notification surface.
