# wtmerge r44 — worktree merge preview + merge

Base `origin/main` b5e628e. Judge v1 9f61367 (v0.5.1)
delta P1#5 (`docs/v1-9f61367-delta.md` on its lane):
`threads.worktree.merge_preview` +
`threads.worktree.merge`, feature
`threads.worktree.merge.v1`. Recorded from v1
`apps/gpuix/src/dialogs/MergeBranch.tsx`,
`apps/gpuix/src/nav/TitleBar.tsx` (menu row +
`mergeSupported` gate), and
`packages/koko-client/src/types.ts` (`WorktreeMerge*`)
at 9f61367, read as text; v1 not run.

Landed:

- `src/wt_merge.rs` pure core: 8-value verdict enum
  (unknown words refuse the shape, never paint as
  mergeable), preview/result parse, capped commit
  list + "And N more.", result line verbatim
  ("Merged into {target} at {head7}." / "Already
  merged into {target}."), dialog state with
  request-id stale-settle drop (v1 request ref),
  target pick clearing the preview, confirm gated on
  `fast_forward` + both heads present, busy refusing
  close/second confirm, refused confirm owing a
  preview refetch (v1 reload; its effect clears
  the problem line, fresh state paints).
- Wire (`features::Call::WtMergePreview/WtMerge`,
  machine-routed like the account calls): preview
  `{thread_id, target_branch?}` (default omitted),
  merge `{thread_id, target_branch,
  expected_source_head, expected_target_head}` with
  the exact previewed heads. Merge success marks
  lists dirty (v1 `refreshLists`); the refreshed
  inspect payload rides unread.
- Entry: header dots button (all three titlebar
  clusters) opens a thread-actions menu only while
  eligible — selected thread in a worktree, local
  daemon lists `threads.worktree.merge.v1` — with
  v1's "Merge branch…" row. Ineligible keeps the
  inert chrome; seeded scenes unchanged.
- Dialog (512 wide, v1 copy): "Merge branch",
  "{source} into a local branch. Fast-forward only.",
  "Checking branches", Into target picker (disabled
  while busy / no targets), commit rows (mono short
  id + subject, 180px scroll), verdict message
  verbatim (text ink for fast-forward/already-merged,
  red otherwise), Refresh / Cancel / Merge
  ("Merging…" while busy), Done after result,
  Escape closes menu/dialog, never while merging.

Owed, named: remote-machine threads stay hidden
until a per-machine `daemon.info.features` read
exists (call already routes by machine; v1 gates on
the thread client's info); subagent exclusion has no
flag on the local Thread row yet; the rest of v1's
header menu (Remove worktree…/fork/export/…) is
still owed surfaces, so the menu carries the merge
row alone; ProblemLine/spoken text and the Select
kit chrome are approximated with house dialog parts;
no seeded merge-dialog scene / parity % (no 9f61367
ref frame yet, recapture owed by the refs lane).
Not release-ready: unsigned, no device test.

Tests: wt_merge core (gate/verdicts/parse/cap/
confirm-gate/stale/pick/result lines), features fold
(rpc shapes, refusal refresh, foreign-thread settle
dropped), main eligibility gate, fake-daemon frames
for both methods with exact params.
