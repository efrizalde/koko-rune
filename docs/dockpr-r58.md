# Round 58 dock: PR/issue detail + issues paging

Lane `feat/dockpr-r58`, base `891b5a6` (merge/r56).
Judge: v1 `a29d4c6` recorded wire — `github.pr.detail
{project_id, number, repo?}` (pull-follow `prCall`,
docs/owed-round3.md), `github.issue.list` offset paging
(docs/dock-rpc.md), LinkedItems rows/sort (r56 lane
`7e8cd46` record: sort menu + search landed, detail and
issues pagination owed).

Audit: sort menu already exists (r56, four checked
sorts, pulls-only) — not redone. PR/issue rows were
inert (`role=button`, no press). Artifact preview still
opens the source tab: there is no webview ticket /
substrate in Rune, so no webview is faked here; that
gap stands (behaviors-left §5).

## Landed

- Row press opens a detail view in the Links pane
  (seeded and live rows): back to list, title, state /
  reason, author, head → base, +/−, labels and linked
  PRs for issues. Kind/state pick and thread/project
  reset close it; a stale settle for another PR drops.
- Live pull requests read `github.pr.detail` through
  the dock fetch lane (`DockFetch::PullDetail`, repo
  omitted for a plain project, never null): state
  (Draft folded), review decision, conflicts, comment
  count, head short sha, checks list with failing
  count. Loading and error-with-retry paint in place;
  only fields the daemon sent paint.
- Follow/Following and Open in browser ride the detail
  (v1 detail-menu verbs; row Follow stays). Open uses
  the existing `open_url_pending` external opener.
- Issues have no detail RPC in the recorded wire, so
  the issue detail is the row's own fields (title,
  author, labels, linked PRs, Open in browser when the
  list reported a URL) — no invented fetch.
- Issues paging: "Show more issues" when `has_more`
  (hidden under search), next page at the loaded count
  (`offset`), appended deduped by repo+number,
  `has_more`/failures from the newest page.

Seeded pulls paint is unchanged (press handler only,
menu closed, list default) — parity-neutral by
construction, no Δ8 claimed.

## Tests

- `pr_detail_parse_and_issues_paging` (dock_rpc):
  detail shape, draft/merge-state, nameless check
  dropped, failing count, non-detail refused; issues
  append dedupe + `has_more` + URL parse.
- `link_row_press_opens_detail_and_issues_page`
  (dock): press queues `github.pr.detail` with repo,
  stale settle drops, kind pick closes, issue detail
  fetches nothing, Show-more offset/append/no-more.

Gate: fmt clean locally (local cargo test starved
under the 12-lane swarm, killed at 28 min in deps);
CI `52238303327` linux fmt + clippy
`--workspace --all-targets -D warnings` green, both
new tests ok, 831 passed / 4 failed — the failures
(task_search, memory_scope popover, queued image
trailing, queued merge order) are pre-existing
r56/r57 interaction debts on untouched surfaces.
Windows job still running at write time.

## Owed still

- Full v1 pulls surface: timeline/comments body, diff
  and files, merge/close/review actions, rename,
  Fix-with-agent popover wiring (spoken store r54).
- Issue body/comments (no recorded issue-detail RPC).
- Artifact preview webview ticket (substrate gap,
  above), sort/kind/state persistence, member-name
  search, image diff compare, Notes page, dock resize.

Not release-ready: unsigned, no device test.
