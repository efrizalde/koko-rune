# Pulls r93: issue detail read (`github.issue.detail`)

Base `7a05503`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/issues/IssueDetail.tsx`
(`Reading`, `Sidebar`, `LinkedPull`, unread row),
`.../issues/useIssue.ts`, `.../issues/model.ts`
(`commentEvents`), `packages/koko-client/src/types.ts`
(`IssueDetailResult`, `IssueComment`,
`IssueLinkedPull`). Prior slice: docs/pulls-r92.md;
its owed list named "issue comment box, titled
linked-pull rows and timeline with
`github.issue.detail`".

## Audit

Rune never read `github.issue.detail`: opening an
issue painted only the list-row snapshot (r86-r92
sidebar rows), so the description, the comments and
the titled closing pulls v1 paints never arrived, and
sidebar values could only ever be as fresh as the
list. v1 `useIssue` reads
`github.issue.detail {project_id, number, repo?}` on
open; `IssueDetail` paints the fetched record
(title/state/author/sidebar), the body in Markdown
(`No description provided.` when empty), comments as
timeline comment rows oldest first, an
"Open on GitHub to read the rest" row when
`comment_count` passes the fetched page, and titled
`LinkedPull` rows (state glyph, `#n title`, same-repo
opens the pull tab, another repo the browser) in
place of the snapshot `#n` labels.

## Landed

- `src/dock_rpc.rs`: `IssueDetail` / `IssueComment` /
  `IssueLinkedPull` + `parse_issue_detail` (no issue
  record, no detail; a missing `comment_count` reads
  as the fetched count so no phantom unread row
  paints), `unread()`, `same_github_repo` (v1
  `githubPull`/`githubRepo` remote compare), and the
  shared `parse_issue_row` behind list + detail.
  `DockFetch::IssueDetail` / `DockData::IssueDetail`.
- `src/daemon.rs`: dispatch `github.issue.detail`
  (repo omitted when absent, never null, as
  `useIssue`).
- `src/dock.rs`: live issue open queues the read
  (seeded rows still snapshot-only); settle guards on
  the open issue; the pane reads title/url/state/
  author and the sidebar rows from the fetched record
  once it lands, paints titled linked-pull rows with
  press targets, then description, comment rows
  (headline + Markdown, 16-line clamp with Show
  more/less as the PR timeline), the unread row, and
  loading / problem-with-retry states (v1 shows the
  problem only with no detail held).

Named deviations: rows sit in the single detail
column (as r86/r92), not v1's reading column +
308px sidebar; avatar picture arm still owed (letter
disc, cf. r84/r88); no remembered-detail cache across
reopens, no refresh/copy-link menu, no Start-a-thread
or comment box yet (below); a same-repo linked pull
opens in this pane rather than v1's pull tab.

## Verification

Pending at first push; updated after targeted gates.

## Owed still

- Issue comment box (`github.issue.comment`), Start
  a thread, refresh/copy-link menu, remembered
  detail cache.
- Verdict card / merge-review-close actions, diff/
  files tab, Reports deviations, Guide tab,
  Actions/Issues negative-cache wiring, inline
  Send-to-agent checkbox, avatar picture arm,
  Address feedback, Fix-with-agent / open-in-Koko /
  Actions link, viewState section/scroll restore,
  row hover cards (r92 list).

Not release-ready: unsigned, no device test.
