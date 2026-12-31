# r68 delegation presentation (judge koko 4dcaca7 v0.5.8)

Base `ff431ce`. v1 read at `4dcaca7` via `gh api`:
daemon `orchestrator/delegation.rs`, client
`delegations.ts` / `problems.ts` / `mentionReminders.ts`,
desktop `subagents/Launch.tsx`, `pals/PalDeskStrip.tsx`,
`pals/PalDetailPane.tsx`, `sidebar/rows.tsx` +
`statusLabel.ts`, `shell/agentToasts.ts`. Continues
`docs/delegation-r67.md` (the 44e1640→4dcaca7 delegation
delta is daemon-only; this lane audits where Rune renders
delegate state against the same judge).

## Verified already matching v1 (not changed)

- **Waiting-to-start delegate** (limit pause holds the
  launch, thread idle, delegation `running`): v1's desk
  strip and Pal Work tab key off thread status only
  (`running`/`awaiting-approval`), so the waiting child
  is absent from the desk and reads "Done" in the Work
  tab there too. Rune paints both identically; inventing
  a waiting badge would diverge. The launch/lineage rows
  (`childState`: delegation running = "Working", awaiting
  = "Needs approval"/"Needs input") live in the
  transcript card surface, another lane's files.
- **Staggered relaunch**: daemon-only timing; each held
  child gets a warning `ProviderNotice` in its own thread
  ("Waiting to start: … reported a rate or usage limit…
  This agent starts at … UTC. Cancel it to stop
  waiting."). Rune's transcript fold drops non-retry,
  non-error notices, so that line never paints — owed,
  in the transcript lane's files, not fixed here.
- Sidebar status words (`Pending approval`/`Working`/…)
  match v1 `threadStatusLabel`.

## Fixed

- **Quota-pause wording in delegated results**
  (`src/features.rs`, `queued_preview`): the
  `agent_results` detail was bare titles joined by
  commas. Now v1 `structuredMessageBody`: one
  `Title: Word — preview` line per agent, word from
  `delegationStatusWord` (Working/Done/Failed/Stopped/
  Interrupted), preview from `resultPreview` — error
  leads a failed/interrupted child and a named terminal
  reason leads it, so a quota-exhausted delegate reads
  "Audit: Failed — Quota exhausted: usage limit
  reached" instead of just "Audit". Test extended in
  the existing `queued_preview` test.
- **Failure toast headline** (`src/agent_toasts.rs`,
  callers `src/main.rs`/`src/daemon.rs`): a failed turn
  toasted the daemon problem's raw `title` or
  `Failed: <raw error>`. Now v1 `failureLine`:
  `describeTurnFailure` headline when a problem is named
  (reusing the transcript fold's `TurnFailure::view`, so
  a usage limit reads "Claude Code reached its usage
  limit", never the raw `…usage limit reached|<epoch>`
  provider text), else `Failed: <error>`. `parse` takes
  the thread's provider kind for the headline label.
  Test: limit-failure case in `parse_kinds_and_bodies`.
- **Mention-reminder result pick** (`src/attention.rs`):
  v1 reads `item.result ?? item.error`; Rune fell through
  to the error when `result` was present but empty. Now
  only a missing/null result falls to the error.

## Owed

- Warning-notice paint for the waiting-to-start line
  (above; transcript lane).
- Delegated-child approval/question toasts announced on
  the root thread under the child's name (v1
  `agentToasts.ts` `rootOf`; Rune keeps no children map —
  pre-existing named gap in `src/agent_toasts.rs`).
- Problem-row fix buttons (from r67).
- No parity number claimed; no seeded scene covers these
  states. Not release-ready: unsigned, no device test.
