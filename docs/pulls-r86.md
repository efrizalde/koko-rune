# Pulls r86: issue label colours, dots and chips

Base `5829d3a`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin in the local v1 source
(`git show 4dcaca7:...`, not run or built):
`apps/gpuix/src/pulls/issues/IssueRow.tsx`,
`issues/IssueDetail.tsx` (`Sidebar`),
`detail/Sidebar.tsx` (`Details` labels row),
`kit/StatusChip.tsx` (`LabelDot`, `LABEL_DOT_GAP`),
`kit/Inspector.tsx` (`InspectorRow`).
Prior slice: docs/pulls-r85.md; its owed list ended
with "labels chips still suppressed when the row
snapshot carried labels (r84 note)".

## Audit

That owed note does not bite on pull requests: a PR
row snapshot never carries labels (`parse_pulls`
drops them, the row builds `labels: Vec::new()`), so
the fetched-detail chips r84 landed already paint,
as v1 `Details` paints them whenever
`pull_request.labels` is non-empty. The real gap is
the issue arm, where the snapshot is the only source
(`github.issue.detail` still owed): `parse_issues`
kept label names and dropped their colours, the
Issues list painted the first two names as bare dim
text with no dot, and the issue detail painted all
names as one dim `a · b` line under the meta. v1
paints a 7px colour dot (`labelColor`, neutral when
the wire colour is not six hex digits) 5px before
each of the first two names at 12px secondary in the
list (`+n` tertiary past two), and in the detail a
Labels inspector row (88px label column) of neutral
status chips with the colour dot, or `None` when
there are no labels.

## Landed

- `src/dock_rpc.rs`: `IssueRow.labels` is now
  `Vec<PrLabel>` (the r84 type), parsed with
  `label_color` exactly as the detail arm parses;
  `issue_matches` reads the name. Parse/search test
  extended with a coloured label.
- `src/dock.rs`: `LinkDetail.labels` carries the
  same `PrLabel`s. The issue row paints dot + name
  for the first two labels (7px dot, 5px gap, name
  12px secondary, `+n` as before). The issue detail
  drops the dim joined line and paints the Labels
  inspector row instead: chips via the existing
  `pr_status_chip`, `None` when empty. The PR
  fetched-labels row no longer conditions on the
  (always empty) snapshot, matching v1 `Details`.

Named deviations: the issue Labels row sits in the
single detail column where the joined line sat, not
in v1's separate sidebar (existing dock shape, as
r84/r85); its label column is the dock's 76px
inspector column, not the issue sidebar's 88px, so
it lines up with the PR inspector rows above it in
the same pane; no x-height dot nudge (`LabelDot`
margin; no font-metrics substrate on this surface,
the centred dot r84 already paints); assignees,
milestone and linked-pull inspector rows stay owed
with `github.issue.detail`, so only Labels paints
from the snapshot.

## Verification

`rustfmt --edition 2024` applied to both touched
files; `ohmyrust audit` 0 errors (229 pre-existing
warnings). Branch CI run 53175164970: linux
`cargo fmt --check` and `cargo clippy --workspace
--all-targets -- -D warnings` passed, `cargo test
--workspace` failed — the same step also failed on
the docs-only run 53174794040 off base `5829d3a`,
so that failure predates this slice (failing test
not named; job logs were unavailable while the
windows job ran). Targeted local
`CARGO_BUILD_JOBS=2 cargo test --bin koko-rune --
linked_sort_and_search_match_v1
pr_detail_parse_and_issues_paging` was stopped at
35m still compiling dependencies on the shared box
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
  needs the Actions page / repair dispatch);
  viewState section/scroll restore with the surfaces
  that paint them; issue comment box, assignees /
  milestone / linked-pull rows and timeline with
  `github.issue.detail`.

Not release-ready: unsigned, no device test.
