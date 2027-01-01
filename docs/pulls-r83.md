# Pulls r83: rename the pull request title

Base `e45db3e`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/detail/Heading.tsx` (`Title`),
`detail/model.ts` + `model.test.ts` (rename arm),
`pulls/useReview.ts` (`rename`), `PrDetail.tsx`
(onChanged wiring), `motion/actionGlyphs.ts`
(`renameTitle` = edit-03). Prior slice:
docs/pulls-r82.md; its owed list named rename
(docs/pulls-r68.md list, open since r68). Parity r81:
dock pulls 94.49/94.20.

## Audit

The detail title painted as bare text: no way to
rename from Rune at all, and `viewer.can_rename` was
dropped at parse. v1 `Title`: a pencil (`edit-03`,
"Rename pull request title", sm icon button) beside
the title only when `viewer.can_rename === true`; the
field takes the title's place at the same height,
Enter or blur saves, Escape cancels, focus returns to
the pencil after an Enter save or a cancel. Saving
trims and refuses empty / multi-line / over-limit
titles with the field kept open and the error under
it (limit 256, GitLab and Bitbucket Cloud 255; noun
follows the host). An unchanged title closes with no
request. A changed one shows at once, posts
`github.pr.action {action: "rename", title}` (repo
omitted when absent, no head sha), refetches the
detail and refreshes the list on accept, and rolls
back to the old title with the reason under the title
on refusal; beginning a new edit dismisses the old
refusal. A second rename while one is in flight is
refused by the submitting guard.

## Landed

- `src/dock_rpc.rs`: `PrDetail.can_rename` parsed
  from `viewer.can_rename`; `DockFetch::PullRename`
  (carries the previous title for rollback) /
  `DockData::PullRename`.
- `src/daemon.rs`: the `github.pr.action` rename
  call, repo omitted when absent, never null.
- `src/dock.rs`: pencil beside the title when the
  daemon said this account may rename (live detail
  only, never seeded/issues); inline single-line
  field at title size, Enter/blur save, Escape
  cancel, focus back to the pencil; `check_title` /
  `title_limit` / `action_failure` ports of the v1
  model arm, field error kept open, typing clears
  it; optimistic title in the fetched detail and the
  row snapshot, accept refetches the detail, refusal
  rolls both back and shows the reason under the
  title until the next edit begins.

Named deviations: the field does not autofocus (no
autofocus substrate on this surface; the pencil press
opens it, a click focuses); no ghProblem/problemLine
kind on
this surface, so a refusal shows the daemon's words
through `actionFailure` only (cf. r82 comment box);
the list row behind the detail refreshes on the next
list read rather than v1's immediate onChanged (the
open detail's snapshot and fetched title move at
once); the dock title stays 16px where v1's pane
title is 20/22px (existing dock heading size, not
this slice).

## Verification

Pending in this lane; results in the lane report and
branch CI. Parity vs `4dcaca7` refs not measured in
this lane (seeded detail has no live viewer, so no
pencil paints there).

## Owed still

- Verdict card / merge-review-close actions (needs
  `assessPullRequest`), diff/files tab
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
