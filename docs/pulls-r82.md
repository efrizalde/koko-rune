# Pulls r82: timeline comment box

Base `2c0b3ae`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/comment/CommentBox.tsx`,
`comment/drafts.ts`, `pulls/client.ts`,
`detail/VerdictCard.tsx` + `detail/model.ts` (audit).
Prior slice: docs/pulls-r81.md; its owed list named
the comment box. Parity r81: dock pulls 94.49/94.20.

## Audit

The detail timeline ended at Load more / the cap link:
no way to comment from Rune at all. v1 ends the
timeline with CommentBox: Markdown textarea
(placeholder `Comment`), Cmd/Ctrl+Enter or the primary
Comment button posts, disabled on an empty draft; the
comment shows at once as a `pending:` row and the box
clears; a failure drops the row, returns the words
unless new text was typed, and says why above the box.
Drafts keep per pull request (`pulls.comment-drafts`,
40 most recent, 65,536 chars, empty dropped), across
switching and restarts. The PR post is
`github.pr.action {action: "comment", head_sha,
inline_comments: []}` with `repo` omitted when absent.

Verdict card audited beside it: it needs the whole
`assessPullRequest` reading (~500 lines in
koko-client `pullRequests.ts`) plus merge/menu/agent
actions; that stays the next pulls slice, not folded
into this one half-way.

## Landed

- `src/dock_rpc.rs`: `DockFetch::PullComment` /
  `DockData::PullComment`.
- `src/daemon.rs`: the `github.pr.action` comment
  call, repo omitted when absent, never null.
- `src/dock.rs`: comment box at the timeline end
  (field fill, min-height, primary Comment right of
  the field row, disabled empty / before the detail
  head loads); Cmd/Ctrl+Enter sends, plain Enter
  adds a line; optimistic `pending:N` You/commented
  row, box clears, draft drops; failure drops the
  row, restores the words when the box is still
  empty, error + Try again above the box. Drafts
  sync on typing (tick), close, and send; restored
  on open; persisted as `pulls.comment-drafts`
  beside `pulls.views` in device prefs, LRU 40.

Named deviations: no ghProblem kind on this surface,
so a blocking failure (signed out / permission /
tool missing) does not disable the box as v1 does —
the error shows and the words return for a retry;
draft key has no machine scoping (no machine part at
this surface, cf. timeline key); the pending row's
relative time is blank until a timeline refetch
replaces it with GitHub's copy (v1 stamps now); the
issue comment box is not ported (issue detail has no
timeline here yet).

## Verification

`rustfmt --edition 2024` on touched files. Targeted
check after the first push; results in the lane
report. Branch CI gates clippy/test. Parity vs
`4dcaca7` refs not measured in this lane (seeded
detail paints no live timeline; the box paints only
on a fetched pull request).

## Owed still

- Verdict card / merge-review-close actions (needs
  `assessPullRequest`), diff/files tab, rename
  (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox, avatar picture arm, Address
  feedback (Timeline.tsx / VerdictCard audit); check
  Fix-with-agent / open-in-Koko / Actions link (r74);
  viewState section/scroll restore with the surfaces
  that paint them; issue comment box with issue
  timeline.

Not release-ready: unsigned, no device test.
