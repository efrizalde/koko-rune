# Round 59 dock: PR body + timeline/comments

Lane `feat/dockpr-r59`, base `2d39651` (main, pin
`74e7be7`, parity 96.4961/96.2044, dock worst 95.3293).
Judge: v1 `74e7be7` protocol recorded from
`packages/koko-client/src/types.ts` (`PrDetailResult`,
`PrPageParams`/`PrPageResult`, `PrTimelineEvent`) and
`apps/gpuix/src/pulls/timeline/{useTimeline,model,
Timeline}.tsx` — read at the pin, not from memory.
Owed list: docs/dockpr-r58.md (timeline/comments body,
diff/files, merge/close/review actions, rename,
Fix-with-agent popover).

Audit: `github.pr.detail` already returns `body`,
`reviewers`, `changed_files` — the r58 parser dropped
them. The timeline wire exists and was unrecorded in
this repo: `github.pr.page {project_id, number, kind:
"timeline", page, cursor?, repo?}` (cursor pages,
`next_cursor` while `has_more`). No RPC invented;
merge/close/review/rename (`github.pr.action`) and
diff/files (`kind: "files"`) stay for later slices.

## Landed

- Detail parse + paint: description body, requested
  reviewers (`@login` list), files-changed count —
  only fields the daemon sent, as before.
- Timeline in the PR detail pane: row press queues
  page 1 beside `github.pr.detail` (repo omitted for a
  plain project, never null); events paint oldest
  first with v1 headline verbs (`commented`, `approved
  these changes`, `requested a review from X`,
  `force-pushed aaa → bbb`, `merged this pull
  request`, …), comment/review bodies, commit
  short-sha + first line, inline-comment counts.
- Load more at the cursor (v1 `useTimeline`): next
  page appended deduped/replaced by event id (v1
  `mergeTimeline`), held cap 300 (v1
  `TIMELINE_LIMIT`), `has_more` only with its cursor,
  in-flight press sends nothing, stale settle for
  another PR drops, kind/state pick + context reset
  + close clear it. Loading / empty ("Nothing has
  happened on this pull request yet.") / error-with-
  retry paint in place; retry re-asks the failed page.
- Seeded paint unchanged (live-only section) —
  parity-neutral by construction, no Δ8 claimed.

Divergence, named: v1 waits for the detail head
before the first timeline page and collapses
consecutive commits into one push row with
All/Comments/Reviews/Commits filters; the dock pane
fetches page 1 with the detail and paints one row
per event, no filters. Inline review comment bodies
paint as a count only.

## Tests

- `pr_timeline_parse_merge_and_headlines` (dock_rpc):
  id-less drop, has_more-needs-cursor, headline verbs,
  page-2 replace-in-place + append; detail body /
  reviewers / changed_files added to the r58 parse
  test.
- `pr_timeline_pages_at_cursor_and_drops_stale`
  (dock): press queues detail+timeline, stale settle
  drops, Load more asks page 2 at the cursor, append
  dedupes, no-more/in-flight send nothing, close
  clears. r58 press test updated for the second fetch.

Gate: fmt clean on changed files locally; no full
local build (memory-bound swarm) — CI is the gate.

## Owed still

- Diff/files (`github.pr.page` kind `files`), merge /
  close / review / rename actions (`github.pr.action`
  + viewer permissions), Fix-with-agent popover
  wiring (spoken store r54), timeline filters +
  commit collapsing + inline bodies.
- Issue body/comments: `github.issue.detail` exists
  in the pin protocol (r58's "no recorded RPC" is
  superseded) — unported, next slice candidate.
- Artifact preview webview, sort/kind/state
  persistence, dock resize (unchanged).

Not release-ready: unsigned, no device test.
