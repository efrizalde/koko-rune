# r67 delegation status (v1 44e1640 → 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8). The delegation slices in
this delta are daemon PRs #2459, #2469, #2476, #2481,
#2483, #2486, #2496, #2501, #2506 — every one touches
only `crates/koko-daemon/src/orchestrator/delegation.rs`
(+ tests, #2496 also `orchestrator.rs`) and says "No UI
change". The desktop diffs in the same range
(`coordinator/AgentItem.tsx`, `subagents/Launch.tsx`) are
the chat-cards restyle, and `packages/koko-client/src/
types.ts` +29 is PR-guide/archive/actions types — none
of it is delegation, and no new protocol field or method
is delegation-shaped (`koko-protocol` model/methods delta
is plan-exit + those same types). Per item:

## Ported (client-visible)

- **Limit reset time in the thread (#2469).** The daemon
  now writes `Your limit resets at … UTC. …` into the
  `permission`/`rate_limit` problem `hint` on the
  `TurnFailed`/`ProviderNotice` events, which the stored
  transcript carries as `turn_summary.error/problem` and
  `notice` rows. Rune dropped both: `fold_entries` read
  only `stop_reason` off the summary and skipped `notice`
  rows, so a limit failure painted nothing. Now
  `TurnFailure`/`TurnProblem` decode off both entries and
  the failed turn paints v1's problem row under the
  answer, copy from `describeTurnFailure` (rate-limit arm
  exact: reset sentence leads the body; no reset named =
  generic wait line, the default pause is never shown as
  a reset). Test:
  `fold_names_the_limit_reset_time_in_the_thread`.
  Owed: the row's fix buttons (Use another account /
  Sign in / Try again + Show details), the full
  `describeProblem` generic fold, and the live
  retry-notice row that clears on success — pre-existing
  gaps, not delta-shaped.

## Daemon-only, proven no UI owed

- **Waiting delegate named in status/wait (#2486).**
  `waiting_until` + `note` ride the `koko_agent_status` /
  `koko_agent_wait` / cancel tool-result JSON, read by
  the parent agent, not by any desktop surface (v1
  desktop unchanged). Rune keeps tool output verbatim
  (`ToolCall.output`, raw JSON text from the projection)
  and labels the rows "Checked/Waiting for delegated
  agents" (`orchestration_label`), matching v1's
  one-line arm. No decode owed; inventing a waiting
  badge would diverge from v1 desktop.
- **Stay running while queued/delegated work will
  restart the agent (#2459).** Pure daemon status: the
  delegation stays `running`, the parent hears nothing
  until the later turn settles. Rune derives running
  verbatim from the wire status word
  (`ThreadRow.running` = `status == "running"` in
  `daemon.rs`), so the corrected status paints as-is.
- **Pause launches on quota retry wording (#2481),
  limit exits/start failures (#2496), full usage window
  with/without reset (#2501/#2506), stagger after the
  pause lifts (#2483), key the pause on the delegate's
  account (#2476).** Launch timing inside the bundled
  kokod only; no field, wording, or status word reaches
  the client beyond the waiting note above. These land
  with the pin move, not this lane.

## Remaining

- Problem-row fix buttons + details disclosure (above).
- Seeded scene/ref for a failed-limit turn; no parity
  number claimed for this lane.
- Not release-ready: unsigned, no device test.
