# Pulls r71: timeline opening row

Base `5c0401f`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/Timeline.tsx` (synthesized
opening event, `describe`), `packages/koko-client/src/
types.ts` (`PullRequest.author` / `created_at`).
Prior slice: docs/pulls-r70.md.

## Audit

The dock timeline painted only daemon events, so a pull
request's history never showed who opened it, and a PR
with no events yet read `Nothing has happened on this
pull request yet.` v1 `Timeline.tsx` synthesizes the
opening event GitHub does not send —
`{id: "opened:<number>", kind: "ready_for_review",
created_at: pr.created_at, author: pr.author}` — leading
the history when `created_at` arrived; `describe` reads
it as `opened this pull request` (a real
ready-for-review keeps its own words). It matches only
the All filter (`matchesFilter`), and chip counts stay
loaded-only (`filterCounts(loaded, …)`), so the opening
row is never counted.

## Landed

- `src/dock_rpc.rs`: `PrDetail.author` / `created_at`
  parsed from `pull_request`; `opened_event(number)`
  ports the v1 synthesis (`None` without `created_at`);
  `headline` reads `opened:` ids as `opened this pull
  request`. Test extended in
  `pr_detail_parse_and_issues_paging` (row present with
  author + words, absent without `created_at`).
- `src/dock.rs`: opening row paints after the filter
  chips under All only, before the loaded events, and
  suppresses the empty text when it is the only row.

Named deviations: chips still paint only once the
timeline page itself has settled (r70 note), where v1
paints the segmented row while loading; no
Inline-comments toggle, avatars, relative times, or
Send-to-agent selection; filter choice not persisted
per PR (v1 `viewState`).

## Verification

`cargo fmt` applied (only touched files changed);
`ohmyrust audit --changed`: 0 errors (187 pre-existing
warnings). Targeted `CARGO_BUILD_JOBS=2 cargo test
pr_detail_parse_and_issues_paging` timed out at 280s
still compiling dependencies on the shared box — no
local pass claimed; branch CI run 53037412799 queued
at push gates clippy/test. Parity vs `4dcaca7` refs
not measured in this lane.

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, checks folding/bar/glyphs and check links,
  head-copy button, rename (docs/pulls-r68.md list).
- Inline comment bodies (count only today); timeline
  chips while the first page loads.
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring.

Not release-ready: unsigned, no device test.
