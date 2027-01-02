# Pulls r92: issue sidebar assignees / milestone / pull requests

Base `8d5cb0b`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/issues/IssueDetail.tsx`
(`Sidebar`, `Person`, `LinkedPull`),
`packages/koko-client/src/types.ts` (`Issue`,
`IssueDetailResult`). Prior slice: docs/pulls-r88.md
(r91 was pull-follow mergeability, no pulls doc); its
owed list named "assignees / milestone / linked-pull
rows … with `github.issue.detail`".

## Audit

That owed note overstates the dependency: the list
payload already carries the fields. v1 `Issue` (the
`github.issue.list` row) has `assignees?: PrPerson[]`,
`milestone?: string` and
`linked_pull_requests?: number[]`, and v1 `Sidebar`
paints, in order, Assignees (`Person` rows or `None`),
Labels (chips or `None`), Milestone (text or `None`),
then a Pull requests row — the detail's titled
`pull_requests` when loaded, else the snapshot's
`linked_pull_requests` as plain `#n` labels, else
`None`. Rune's `parse_issues` dropped `assignees` and
`milestone` outright, and the issue detail painted
only the Labels row (r86) plus a dim
`Linked pull requests: #1, #2` line under it — no
assignees, no milestone, and the linked pulls in
neither v1's row shape nor its `None` state.

## Landed

- `src/dock_rpc.rs`: `IssueRow` carries `assignees`
  (logins, empties dropped — the same read as the PR
  detail arm, now one shared `parse_assignees`) and
  `milestone`; `parse_issues` reads both off the
  list row. Parse assertions extended in
  `pr_detail_parse_and_issues_paging`.
- `src/dock.rs`: `LinkDetail` carries both from the
  row snapshot. The issue detail paints the v1
  sidebar rows in v1 order — Assignees (`pr_person`
  rows), Labels (unchanged), Milestone, Pull
  requests (`#n` labels, the v1 snapshot arm) — each
  with the `None` fallback, replacing the dim linked
  line.

Named deviations: the rows sit in the single detail
column at the dock's 76px inspector label column, not
v1's 88px sidebar column (as r86); the avatar picture
arm is still owed (letter disc, cf. r84/r88); titled
linked pulls with state glyphs and press targets stay
owed with `github.issue.detail` (the snapshot arm
paints exactly what v1 paints before that detail
lands); values are the list snapshot's, so a change
since the list loaded reads stale until the detail
fetch lands (as r87's pill).

## Verification

`cargo fmt --check` clean; `ohmyrust audit` 0 errors
(248 pre-existing warnings). Branch CI run
53239099464: linux `cargo fmt --check` and
`cargo clippy --workspace --all-targets --
-D warnings` passed; `cargo test --workspace` failed
— the same step also failed on base main `8d5cb0b`
(run 53236086799), so that failure predates this
slice (failing test not named; job logs unavailable
while the windows job ran). Targeted local
`CARGO_BUILD_JOBS=2 cargo test --bin koko-rune --
pr_detail_parse_and_issues_paging` was stopped at
32m still compiling dependencies on the shared box
— no local pass claimed. Parity vs `4dcaca7` refs
not measured in this lane (seeded scenes paint no
live issues).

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
  them; issue comment box, titled linked-pull rows
  and timeline with `github.issue.detail`; row hover
  cards.

Not release-ready: unsigned, no device test.
