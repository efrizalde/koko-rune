# Diff line comments (dock Changes, r31)

Recorded from v1 `f568c48a088ddc6cb621a058edb413df64563601`
(latest koko main at lane start; delta 04b022b -> f568c48,
113 commits, incl. PR #1744 desktop diff line comments and
PR #1763 turn comments marked stale when later turns change
their lines): `apps/gpuix/src/dock/diffComments.ts`,
`diffCommentQueue.ts`, `DiffComments.tsx`, the FileDiff
wiring in `Diff.tsx`, `shared/lib/diff.ts`
(`parseUnifiedDiff`), and `diffComments.test.ts` as judge.

## Record: koko-rune before this lane

- No diff comments at all: no queue, no editor, no cards,
  no bar, no stale marking (grep: zero hits outside syntax
  highlighting). The Changes pane is the file list; patches
  load only for Find in diff (`threads.diff`
  `include_patch:true`, sequential per file). There is no
  per-file diff body to click lines in (v1 `all` tab /
  FileDiff body still owed, docs/find-in-diff.md).
- Composer draft seeding existed only as question-restore
  merge (`settings::merge_restore_text`).

## v1 behaviour recorded

- Entirely client-local: no daemon RPC carries comments.
  The queue lives in saved UI state (`koko.diff.comments`),
  per thread, caps 50/thread and 100 threads (newest kept),
  stored shape validated on read (off-shape dropped).
- A comment anchors by path, side (new/old), line range,
  exact quoted lines (cap 100, truncation flagged), text,
  stale flag, and source key (`thread`, `turn:<id>`,
  `commit:<hash>`, `branch:<base>`, `uncommitted`,
  `staged`). Only its own source revalidates it.
- Start: click a diff line (second click extends the range)
  or the Comment button (first changed line, keyboard
  path). Editor: `Comment on <path>:<range>`, Lines start
  to end fields, quoted lines in diff colors, textarea
  "Your comment on these lines…", Cancel / Queue. Queueing
  never sends; toast `Comment queued on <label>`; full
  queue warns instead.
- Cards under their file: label, `Stale, code changed
  since`, Edit/Remove, quoted lines, truncation note, text;
  edit inline with Cancel/Save.
- Bar (v1 `all` mode): `N queued comment(s) · M stale`,
  Clear, Send to composer. Sending seeds the composer
  draft (appending like a restore) with one structured
  block per comment (header ``Review comment on
  `path#Lx-Ly` (lines x-y):``, diff fence with markers,
  truncation/stale notes, the user's words) plus the
  handoff rule, clears the queue, toast `N comment(s)
  added to the draft`. The message itself never sends.
- Revalidation on a refreshed patch: anchor holds if the
  range still quotes the same lines; a block moved as one
  piece to exactly one other range follows; changed /
  vanished / ambiguous goes stale, never re-pointed.
  Renames carry the comment to the new path (group prefix
  preserved) and revalidate there.
- PR #1763: turn/commit comments recheck against the
  cumulative thread patch (bar mount / queue change / turn
  completed / workspace reverted). An all-added quote that
  no longer appears as one contiguous block goes stale;
  context/removed quotes are left alone; never un-stales
  or moves. A truncated thread patch proves nothing.
  A reverted source's comments all go stale.

## Ported (feat/diff-r31)

- `src/diff_comments.rs`: faithful port of anchoring
  (quote/reanchor/rename/first-changed), stale-against-
  thread-patch, label/serialize (fence widening past quoted
  backticks), stored-shape parse, and the per-thread queue
  (caps, revalidate, recheck, stale-source). Tests port
  every `diffComments.test.ts` case.
- Dock wiring (live Changes pane; seeded scenes untouched,
  so parity snaps vs the 04b022b refs — old pin, labelled
  as such — are unchanged by construction):
  - Per non-binary file row: queued cards, editor, or
    `Comment on a line in this diff.` + Comment button.
    v1 mounts these in the open file diff; this pane has
    no diff body yet, so they sit under the file row.
  - Comment loads the file's patch via the existing
    `threads.diff{path, include_patch:true}` call (new
    `CommentPatch` fetch seam, same wire as FindPatch) and
    opens the editor on the first changed line; range
    fields quote live from that patch.
  - A settled patch revalidates the file's same-source
    queue; a thread-source patch rechecks turn/commit
    comments (queued on changes refresh and after queueing
    a comment; truncated patches skipped).
  - Queue persists in `diff-comments.json` at the app root
    (v1 saved-state shape, same validation/caps), saved on
    every mutation, empty queue drops the file.
  - Bar above the file list with Clear / Send to composer;
    send appends the serialized blocks to the composer
    draft and clears the queue, notice names the count.

## Left / owed

- Line-click start + range extension need the FileDiff
  diff body (owed with the `all` tab); the Comment button
  + range fields are the keyboard path meanwhile.
- Editor range fields don't clamp on type like v1 (parse
  refuses < 1 / non-numeric by quoting nothing and
  disabling Queue).
- Colorblind diff palette for quoted lines follows the
  diff-settings lane; theme green/red used here.
- Discarded-turn stale marking (`stale_source`, v1
  `sourceDiscarded` from transcript blocks) is ported and
  tested but not yet triggered: the dock has no
  discarded-turn set. Turn-completed/workspace-reverted
  already refresh Changes, which re-runs the recheck.
- No v1 ref capture exists for these surfaces (new since
  the 04b022b refs), so no Δ8 claimed.
