# Pulls r88: issue row author avatar

Base `11caac8`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/issues/IssueRow.tsx`,
`apps/gpuix/src/kit/Avatar.tsx`. Prior slice:
docs/pulls-r87.md.

## Audit

v1 `IssueRow` paints the meta row as repo badge,
then a growing labels block, then the linked pull
requests and the author's `Avatar` at size 16 at
the row's right end. Rune painted badge and labels
(r86) and the linked count, but left-packed all of
it and dropped the author entirely — `IssueRow`
carried `author` (search only) and `issue_row`
never received it, so no avatar painted and the
linked count sat beside the labels instead of at
the right end.

## Landed

- `src/dock.rs`: `issue_row` takes the author,
  inserts a growing spacer after the labels (v1's
  growing labels block), so the linked count and
  the existing 16px `avatar_disc` (v1 `Avatar`
  letter arm, shared with timeline/inspector rows)
  sit at the meta row's right end, gap 8 as v1.
  Call site passes `issue.author`; no parse change
  (`author` already parsed).

Named deviations: the avatar picture arm is still
owed (`author_avatar_url` not parsed; the letter
disc paints, as in v1 until a picture arrives, cf.
r81/r84); the hover card (author, updated time)
stays owed with the other row hover cards.

## Verification

Recorded in the lane report; parity vs `4dcaca7`
refs not measured in this lane (seeded scenes paint
no live issues).

## Owed still

- Verdict card / merge-review-close actions (needs
  `assessPullRequest`), diff/files tab
  (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox, avatar picture arm, Address
  feedback (Timeline.tsx / VerdictCard audit); check
  Fix-with-agent / open-in-Koko / Actions link (r74,
  needs the Actions page / repair dispatch); viewState
  section/scroll restore with the surfaces that paint
  them; issue comment box, assignees / milestone /
  linked-pull rows and timeline with
  `github.issue.detail`; row hover cards.

Not release-ready: unsigned, no device test.
