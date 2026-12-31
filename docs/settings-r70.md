# Settings r70 — search Enter picks first result

Lane `feat/r70-settings`, base `origin/main` `83b0844`
(judge koko `4dcaca7` v0.5.8 = pin). Owed item from
`docs/settings-r69.md`: "Enter-to-pick-first and
arrow-key row focus: the search field has no
submit/key seam here yet, so the highlighted first
row is pointer-only."

## Comparison (v1 judge)

- v1 `SettingsScreen.tsx` at `4dcaca7` (read as text
  via gh api): the search `SearchField` carries
  `onSubmit={() => { if (results[0])
  selectResult(results[0], true) }}` — Enter picks
  the first ranked row, no rows is a no-op.
  `selectResult` lands on the tab/section/control
  and clears the query.
- The port already had every piece except the seam:
  r69 ranked rows with the first row highlighted,
  `enter_settings_tab` as the shared pointer pick
  (clears the query, runs mount reads), and
  `text_input` `on_submit` used elsewhere (dock file
  find). The r69 note that no submit seam existed
  was wrong about `on_submit`; only arrow-key row
  focus truly lacks one here.

## Ported

- `submit_settings_search` in `src/settings.rs`:
  first `search_results` row for the typed query
  goes through `enter_settings_tab` unchanged;
  blank/no-match queries pick nothing and keep the
  typed text. Wired as the search field's
  `on_submit`.
- Test `search_submit_picks_first_result` pins the
  exact-tab landing + query clear, and the
  no-match/blank no-ops keeping the query.

## Left (named, not hidden)

- Arrow-key row focus + Enter/Space on a focused
  result/tab row (v1 `moveResultFocus`, rows
  `tabIndex={0}`): result rows are not focusable
  here and key routing for them lives in
  `src/rest.rs`, outside this lane's files.
- Scroll/tint/focus on the landed row itself (v1
  `anchor.ts`), accent folding (`foldSearchText`),
  within-kind tie order — as r69 left them.
- Remaining cycle-on-press selects: schedule
  editor, pairing expiry (pair dialog is a clipped
  480 scroll panel; the column popover anchor does
  not reach it). Coordinator defaults pane itself
  is still the honest not-ported row.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt --check` on the touched tree (see
  commit); no full local clippy/test suite (1.5
  shared CPUs, 12 lanes) — CI is the full gate
  (fmt + clippy `-D warnings` + test + snaps),
  including the new test.
