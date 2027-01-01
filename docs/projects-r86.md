# Round86 projects: stopped child wears the stop glyph

Lane `feat/r86-projects` off `5829d3a`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx` (`ChildRow`,
`rowPhase`), `packages/koko-client/src/
subagents.ts` (`subagentPhase`) and
`delegations.ts` (`childState`), read as text via
gh api, plus `docs/projects-r85.md` remaining
items. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

The r85 remaining list named the child stopped
glyph as missing a local phase signal. It still
is: Rune keeps only `subagent: bool` on a child
row, so a stopped/interrupted/cancelled child
paints the done check, exactly like a completed
one. v1 `rowPhase` reads `subagent.status`
first, else the delegation phase: `completed`
is done, `failed` is failed, and
`stopped`/`interrupted`/`cancelled` is stopped,
painting the filled stop square (10px, muted
0.5) instead of the check (12px, muted 0.55);
the failed octagon stays 12px red. Working
words (`pending`/`running`/`waiting`/
`stopping`) paint no result glyph at all.

- `daemon::ThreadRow::child_status`: the wire
  status word, `subagent.status` when a subagent
  record rides the row, else `delegation.status`
  (v1 `rowPhase` precedence); empty otherwise.
  Rides into `Thread::child_status` beside
  `child_started_at`, as that stamp does.
- `child_result` (`src/projects.rs`): the phase
  word decides done/failed/stopped; no word
  keeps the old fallback (failed status/problem
  -> failed, else done), and a working word or
  a running/pending thread paints none.
- `child_working` also reads the working words,
  so a child whose thread status lags its phase
  still counts busy and cannot be dismissed.
- `child_row`: paints the stop square for a
  stopped child; the done check's ink corrects
  to v1 `muted(0.55)` (it painted `dim(0.55)`).

Known approximation, unchanged: a child carrying
both records reads its subagent word here, as
v1 `rowPhase` does for the glyph; v1
`isChildWorking` reads the delegation first, so
the busy/dismiss verdict can differ for that
rare both-records child.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface) still offers Settle
  where the stamp is absent; Projects/Recents root-row
  mark dim 0.6 (`src/main.rs` thread rows, shared).
- Live run anchor for recent-activity ordering, child
  hold/Leave + visibility window (needs the
  `completed_at` clock beside this status word),
  omitted counts in the remaining surfaces,
  monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`, card-press split, project
  favicon plate on `ProjectMark`.
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `child_result_glyph_matches_v1_phase`
(done/failed/stopped words, working words,
no-word fallback) and the `parse_lists` row
assertions for the status word's precedence.
fmt, clippy, and targeted test results are recorded
in the lane return; no parity % claimed here
beyond that evidence.
