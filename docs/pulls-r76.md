# Pulls r76: per-PR viewState (filter + inline)

Base `a44d9e3`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/viewState.ts` (`readView` /
`saveView` / `emptyView`, `pulls.views`, LRU 80),
`timeline/Timeline.tsx` (filter/inline restore + save,
unknown filter reads All), `dock/LinkedItems.tsx`
(view key `koko.dock.links.<scope>.<project>.<repo>:<n>`).
Prior slice: docs/pulls-r75.md; its owed list named
per-PR viewState persistence (filter + inline toggle).

## Audit

Every detail open reset the timeline filter to All
and inline comments to shown; v1 restores both per
pull request across close/reopen and restarts, and
saves on each chip/toggle pick.

## Landed

- `src/dock.rs`: `pulls.views` held on the dock,
  loaded once live from `device-prefs.json` (seeded/
  tests write nothing), saved sibling-preserving via
  temp + rename like the note tabs. Opening a PR
  restores filter + inline under the v1 dock view
  key; chip/toggle picks save through
  `set_pr_timeline_filter` / `toggle_pr_timeline_inline`.
  `pr_view_normalized` ports `readView` whole
  (section/file/filePage/query/lines/filter/inline/
  timelinePages/scroll validation + clamps), so a
  save writes the full normalized view and never
  drops fields Rune does not paint yet; newest last,
  oldest past 80 dropped (v1 `saveView` LRU).
  Test `pr_view_restores_filter_and_inline_per_pull_request`
  (restore, per-PR isolation, file shape, malformed
  normalization, LRU trim).

Named deviations: view key uses the bare thread id
(`home` when none) — Rune has no machine sync key
yet, same stance as the dock strip; section/file/
query/lines/timelinePages/scroll round-trip but are
not painted/restored yet (no Changes tab or reading
position in the dock detail); save is immediate, not
v1's 400ms debounce.

## Verification

`rustfmt --edition 2024` on the touched file (only
this slice's hunks changed); `ohmyrust audit
--changed`: 0 errors, 11 pre-existing warnings. No
local compile claimed (shared box, 11 sibling lanes)
— branch CI gates clippy/test. Parity vs `4dcaca7`
refs not measured in this lane (no visual change:
same chips, restored state).

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox and avatars; check
  Fix-with-agent / open-in-Koko / Actions link (r74);
  viewState section/scroll/timelinePages restore with
  the surfaces that paint them (above).

Not release-ready: unsigned, no device test.
