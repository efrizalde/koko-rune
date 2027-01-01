# Pulls r74: checks grouping/folding/bar/links + head copy

Base `1f92ca2`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/detail/Sidebar.tsx` +
`detail/model.ts` (`foldChecks`, `checksSummaryLine`,
`barSegments`, `foldedWords`, `groupSubtitle`),
`packages/koko-client/src/pullRequests.ts`
(`checkBucket`, `checkWord`, `groupChecks`,
`summarizeChecks`), `types.ts` (`PrCheck`,
`PrChecksSummary`). Prior slice: docs/pulls-r73.md;
its owed list named checks folding/bar/glyphs and
check links, and the head-copy button.

## Audit

The detail pane painted every check as a bare
name + lower-cased conclusion row under
`Checks · N failing`: matrix shards repeated, passed
checks buried the failures, no summary line, no bar,
no links, and the daemon's `url` / `is_required` /
`allow_failure` / `workflow_name` / start-end times
plus `pull_request.checks_summary` were dropped at
parse. An allowed-to-fail job also counted as
failing. The head row was a static short sha with no
copy affordance (v1 `Copy head commit`).

## Landed

- `src/dock_rpc.rs`: `CheckRow` parses url, required,
  allow-failure, workflow, started/completed;
  `bucket()`/`word()` port v1 `checkBucket`/
  `checkWord` (status-context, queued vs running,
  allowed-to-fail folds skipped with its word);
  `ChecksSummary` (tally, summary line, bar segments)
  parsed from `checks_summary` with tally fallback;
  `group_checks` folds matrix shards into one row per
  job (failed → running → passed → skipped, first-seen
  inside a bucket, shard detail, Required subtitle,
  elapsed first-start to last-end or now, link = first
  failing shard); `CheckRows` folds passed/skipped
  behind the disclosure counting checks, not jobs.
  `failing_checks` now reads the bucket, so
  allowed-to-fail no longer counts. Tests:
  `checks_bucket_word_group_and_fold_follow_v1` new,
  parse assertions extended in
  `pr_detail_parse_and_issues_paging`.
- `src/dock.rs`: checks section paints the summary
  header, bucket bar (flex by count), open
  failed/running group rows with bucket glyphs,
  subtitle and elapsed, the `N passed · M skipped`
  fold disclosure (state per detail, starts folded),
  and rows with a URL open it in the browser. Head
  row gains the copy button (full sha to clipboard,
  `Copied` state, reset per detail).

Named deviations: no Fix-with-agent rows, no
open-check-inside-Koko (browser only), no
Open-runs-in-Actions link; pending glyph is the clock,
not v1's running/queued arcs; head-copy `Copied` has
no flash timer (resets on detail change); emoji
stripping covers common pictograph blocks, not the
full Unicode `Extended_Pictographic` property;
elapsed is whole seconds.

## Verification

`cargo fmt` applied (only touched files changed);
`ohmyrust audit --changed`: 1 error in untouched
`src/settings.rs` (pre-existing `PROD_UNWRAP`), 195
findings total, none new in the touched files'
error set. Targeted `CARGO_BUILD_JOBS=2 cargo test --
checks_bucket_word_group_and_fold_follow_v1
pr_detail_parse_and_issues_paging` timed out at
1400s still compiling dependencies on the shared box
(exit 124, no errors in the log) — no local pass
claimed; branch CI run 53066229803 queued at push
gates clippy/test. Parity vs `4dcaca7` refs not
measured in this lane.

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; per-PR
  viewState persistence (filter + inline toggle);
  inline Send-to-agent checkbox, avatars, relative
  times (r73 notes); check Fix-with-agent /
  open-in-Koko / Actions link (above).

Not release-ready: unsigned, no device test.
