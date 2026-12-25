# Transcript r30: Koko-tool labels, patch paths (vs koko `04b022b`)

Base `ea9b361` (origin/main at lane start). Latest
efrizalde/koko main re-verified `04b022b` (v0.4.5) at
lane start = pin/refs/bundled kokod; judge is v1 source
at that pin (`packages/koko-client/src/toolActivity.ts`,
`agentItemTools.ts`, `orchestrationTools.ts`,
`previewTool.ts`, `toolSurface.ts`, `workRun.ts`).
Scope: `src/transcript.rs` + this doc only. The scroll
fix (`50edf43`, `items_start` on the transcript scroll
row) is untouched — no layout code changed.

## Became real

- Agent-item labels (v1 `agentItemLabel`): `koko_notes_*`
  / `koko_task_*` under any harness spelling
  (`mcp__koko__koko_task_claim`, bare pi name) now read
  "Searching notes for “scroll”", "Read note “Title”"
  (title from the result envelope, MCP content text
  included), "Claimed ADE-14 +2" (key + claim count from
  the result, input key as fallback), tense-aware, with
  v1's "Failed to …" error arms on member rows. Before:
  humanized "Using Koko · Task Claim".
- Orchestration labels (v1 `orchestrationLabel`):
  delegate/status/wait/cancel/capabilities,
  thread interrupt/rename/send one-liners, tense +
  "Unable to …" error arms.
- Preview-open label (v1 `previewToolLabel`): "Opened
  preview · mockup.html" (title, else file name, else
  host), "Unable to open preview" on error.
- Summary categories (v1 `toolSummaryPhrases` order):
  computer-surface calls (name arm + result
  `_meta["codex/toolSurface"]` kind) count "used your
  computer N times"; agent-item reads "read N notes and
  tasks", writes "changed N notes and tasks",
  notes_search/tasks_list count as searches;
  orchestration counts as a plain tool (was "delegated
  N tasks" via the Delegate kind). Grouped image reads
  verified + locked by test: distinct images count once
  ("Read 1 file · read 2 images").
- Changed-paths patch-header arm (v1 `patchPaths`):
  an edit naming no `changes[]`, location, or direct
  path now names its files from OMP hashline headers
  (`[src/a.ts#1a2b]`, hash stripped) or
  `*** Add/Update/Delete/Edit File:` headers — in the
  member row, the run summary distinct-file count, and
  the sole-action target. Direct path/locations still
  win, per v1 `changedPaths(input, edit)`.

## Still owed (exact)

- Run summary runtime-task/thought blocks and live-work
  runtime tasks + undecided approvals: `Turn` models no
  runtime_task/approval/thinking blocks and the daemon
  projection (`src/daemon.rs`, parallel lane) drops
  them, so `run_summary`/`has_live_work` cannot see
  them yet. Needs the block model + projection first;
  not faked here.
- Read-filename click → saved result-image preview: no
  file-chip click / image viewer surface in
  transcript.rs; needs the press wiring + viewer.
- Agent-item result cards (placement under the answer,
  change summary) and delegate/send rich rows: labels
  only this lane.
- Computer label rows (app name, screenshots): summary
  category only; row still humanized.
- Quoted-title clip is by char, v1 clips by grapheme.

## Gate

fmt + clippy `--all-targets -D warnings` + full test
suite (see lane report). No snap/parity claim: seeded
scenes carry none of these calls, paint unchanged.
