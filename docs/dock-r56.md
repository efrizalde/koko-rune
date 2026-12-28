# Round 56 dock/editor: PR sort menu + linked search

Lane `feat/dock-r56`, base origin/main `bf2682a` (r55 merged).
Judge: v1 `a29d4c6` `dock/LinkedItems.tsx`,
`dock/linkedItemsModel.ts` + test, `pullRequests.ts`
`readinessGroup`, read as text.

Basics audit: dock parity stays at the text-AA floor
(95.1386 worst surface, editor-dark 94.28 vs a29d4c6;
r49/r50/r55 audits, no dock-local paint lever), rich-Markdown
+ binary diff previews r55, multi-buffer tabs r53. The
contained owed slice in PR/Notes depth: the Links Sort pill
cycled three invented orders (daemon / number-desc / title)
with no menu, showed on Issues too, and search matched title
only. v1 has four named sorts in a checked menu, pull
requests only, stack-aware ordering, and title/number/author/
branch-or-label search with exact `#12`/`!12` refs.

## Landed

- Model (`dock_rpc.rs`): `LinkedSort` + `LINKED_SORTS`
  (Recently updated / Merge readiness / Blocked on me /
  Number), `readiness_group` ported 1:1 (merged/closed none,
  draft, danger-or-Behind needs attention, approved/clean
  approved, else awaiting review), `sort_linked_pulls` ported
  1:1 (stack = base is another's head in the same repo, moves
  as one block base-first, block takes most urgent member's
  place or lowest number; Updated only re-gathers scattered
  stacks), `pull_matches`/`issue_matches` (exact `#n`/`!n`,
  else title/number/author/head-branch or label names).
- Parse: `PullRow` gains repo/head/base/author/readiness,
  `IssueRow` repo/author, folded at parse like `rowReason`.
- Pane: Sort pill is pull-requests-only (v1), aria label
  `Sort: {label}`, toggles a 208px checked menu
  (`dock-links-sort-{value}`) anchored under the header row,
  pick sets the sort and closes; kind/state pick closes it.
  Ordering applies sort-then-match as v1. Seeded pulls scene
  unchanged: same pill paint, menu closed, daemon order is
  the default — parity-neutral by construction, no Δ8
  claimed this lane.

## Tests

`linked_sort_and_search_match_v1` mirrors
`linkedItemsModel.test.ts` case for case: mixed states with
#12 stacked on #11 under all four sorts, blocked-vs-readiness
approved/awaiting flip, scattered stack under every sort,
cross-repo head name is not a stack, exact-ref/branch/author/
label search.

Gate: fmt clean locally; CI linux `52213343293` fmt +
clippy `--workspace --all-targets -D warnings` green,
`linked_sort_and_search_match_v1` ok, 812 passed / 1 failed —
the failure is r55 composer's
`queued_actions_hide_at_rest_and_steer_pill_reveals_on_hover`
(main.rs lone-row focus), untouched by this lane. Local
cargo test starved under the 12-lane swarm and was killed;
CI is the record, as r51-r55. ohmyrust CLI not on PATH in
this lane.

## Owed still

- Sort/kind/state persistence per thread+project scope (v1
  `koko.dock.links.*`); ours stays in-memory like kind/state
  already were. Group member display-name search (dock does
  not carry member names). PR/issue detail views, issues
  pagination ("Show more issues"), image diff compare,
  commit-history picker, artifact webview, Notes page,
  dock resize (behaviors-left §5).

Not release-ready: unsigned, no device test.
