# Pulls r87: issue state pill

Base `d63e6eb`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin in the local v1 source
(`git show 4dcaca7:...`, not run or built):
`apps/gpuix/src/pulls/issues/IssueDetail.tsx`
(`StatePill`, header), `issues/model.ts`
(`stateWord`), `packages/koko-client/src/types.ts`
(`Issue`: the list payload carries `state` and
`state_reason`). Prior slice: docs/pulls-r86.md.

## Audit

v1 paints an issue state pill in the detail header
beside `#n`: Open (green, target glyph) for anything
not CLOSED, Closed (link tone, check glyph) for a
completed close, Not planned (secondary, cancel
glyph) for `state_reason: NOT_PLANNED`; h20, radius
6, glyph 13px, word 12/500, tone at 12% behind
(secondary on a 7% ink wash). Rune dropped `state`
and `state_reason` in `parse_issues`, so the issue
detail had no pill at all and read `Issue #n` in
the meta for every state — a closed-as-not-planned
issue looked exactly like an open one. The pull
request arm got its pill in r85; this is the issue
arm of the same surface.

## Landed

- `src/dock_rpc.rs`: `IssueRow` carries `state` and
  `state_reason`, parsed in `parse_issues` exactly
  as listed; parse test extended.
- `src/dock.rs`: `LinkDetail` carries both from the
  row snapshot. `issue_state_word` ports v1
  `stateWord` exactly (no state loaded, no pill);
  `issue_state_pill` paints it in the pull request
  pill's geometry and slot under the title, with a
  new concentric `TARGET` glyph for Open and the
  existing check/cancel circles for the closes.
  The meta keeps just `#n` whenever a state has
  loaded, as the PR arm already did; the stateless
  `Issue #n` fallback is unchanged, so seeded
  scenes paint no pill. Assertions beside the
  `pr_state_word` ones.

Named deviations: the pill sits under the title
where the PR pill already sits, not on v1's header
line (existing dock heading shape, as r85); the
Closed tone is the dock's `accent_fg` standing in
for v1 `t.link` (`--color-text-accent`); secondary
ink is `dim(0.72)` as r85; glyphs are the dock's
circle set, not v1's hugeicons artwork; the state
is the list snapshot's, so a state changed since
the list loaded reads stale until
`github.issue.detail` lands (still owed, with the
issue timeline/comment box and assignees /
milestone / linked-pull rows).

## Verification

`rustfmt --edition 2024` applied to both touched
files. Targeted test run and branch CI results are
in the lane report. Parity vs `4dcaca7` refs not
measured in this lane (seeded scenes paint no live
issues).

## Owed still

- Verdict card / merge-review-close actions (needs
  `assessPullRequest`), diff/files tab
  (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox, avatar picture arm,
  Address feedback (Timeline.tsx / VerdictCard
  audit); check Fix-with-agent / open-in-Koko /
  Actions link (r74, needs the Actions page /
  repair dispatch); viewState section/scroll
  restore with the surfaces that paint them; issue
  comment box, assignees / milestone / linked-pull
  rows and timeline with `github.issue.detail`.

Not release-ready: unsigned, no device test.
