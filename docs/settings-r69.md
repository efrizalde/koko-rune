# Settings r69 — ranked search result rows

Lane `feat/r69-settings`, base `origin/main` `17815aa`
(judge koko `4dcaca7` v0.5.8 = pin). Not the requests
sections of `src/settings.rs` (another lane). Evidence:
v1 `apps/gpuix/src/settings/sections.ts`,
`SettingsScreen.tsx`, and
`packages/koko-client/src/searchText.ts` at `4dcaca7`
read as text via gh api; owed item named in
`docs/settings-r68.md`.

## Comparison (v1 judge)

- r68 indexed the full 149-entry section/control index
  but a live query still only filtered the tab list:
  no ranked rows, no per-control landing, no 16 cap,
  spoken count was the visible-tab count, and the
  empty state had no Clear search button.
- v1 `searchSettings` ranks tab/section/control rows:
  exact tab 0, exact heading 1, heading prefix 2,
  heading match 3, keyword/alias 4, tab description 5;
  a heading match puts its tab first, a keyword match
  puts the section/control first, controls ahead of
  sections at the same score, `SETTINGS_RESULT_LIMIT`
  16, first row highlighted as the Enter target, rows
  show title + `Section · Tab` (control) or tab label
  (section) at 12px secondary, aria
  `Title, Section, Tab`. Matching is phrase-or-all-
  words with surrounding quotes as syntax, terms
  deduped/capped at eight, lone `snake_case` also
  matching its spaced parts. Empty state: the line
  (query as typed) plus a ghost Clear search button.

## Ported

- `search_results()` in `src/settings.rs` with the v1
  tiers/group/order rules over the existing index
  (section = entry whose id is its section, control
  otherwise; holding-section title looked up from the
  index) and `TABS` label/keywords/description.
- Nav paints the ranked rows while searching (28px,
  first row wash-highlighted, tab glyph, title +
  secondary label, result keys/aria as v1), browsing
  keeps the grouped tab list untouched. Picking a row
  lands via the existing `open_section` deep link;
  the tab mount reads (accounts/machines/storage/
  browser/computer) were extracted unchanged into
  `enter_settings_tab` so tab and result presses share
  them. Spoken count is now the result count; empty
  state gains Clear search.
- Test `ranked_search_results_match_v1_tiers` pins
  exact-tab, exact-control + section title, keyword
  section-first, heading-prefix tab-first, all-words,
  quoted phrase, the 16 cap, and empty/no-match.

## Left (named, not hidden)

- Scroll/tint/focus on the landed row itself (v1
  `anchor.ts`): Rune still lands on the tab/sub-page
  only; no row anchor substrate in the settings pane.
- Enter-to-pick-first and arrow-key row focus: the
  search field has no submit/key seam here yet, so
  the highlighted first row is pointer-only.
- Accent folding (`foldSearchText` diacritic
  stripping) not ported; index copy is ASCII, a typed
  accent misses as before.
- Within-kind tie order follows Rune's index order,
  not v1's separate section/control list order.
- Remaining cycle-on-press selects: schedule editor,
  pairing expiry. Coordinator defaults pane itself is
  still the honest not-ported row.
- Not release-ready: unsigned, no device test.
