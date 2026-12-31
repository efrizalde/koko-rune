# Pulls r73: inline comment bodies + toggle

Base `8e90eed`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/Timeline.tsx`,
`packages/koko-client/src/types.ts`
(`PrTimelineInline` / `PrTimelineEvent`).
Prior slice: docs/pulls-r72.md; owed list there named
inline comment bodies and the Inline-comments toggle.

## Audit

A review event painted only `N inline comments`; the
daemon already sends the first 20 bodies
(`inline_comments[]`: path, optional line, body, url)
and the dock dropped them at parse. v1 `Timeline.tsx`
paints each under its review (`InlineComment`: mono
path, `line N` or `outdated` when unanchored, Markdown
body), names any remainder `and N more inline
comment(s) on GitHub`, and gates both behind the
`Inline comments` PickerChip beside the filter chips,
selected/shown by default.

## Landed

- `src/dock_rpc.rs`: `TimelineInline` +
  `TimelineEvent.inline_comments` parsed (line 0 or
  absent reads unanchored, never line 0). Test extended
  in `pr_timeline_parse_merge_and_headlines`.
- `src/dock.rs`: `pr_timeline_inline` state (default
  on, reset per detail like the filter); toggle chip
  beside the filter chips; review events paint each
  inline comment's mono `path · line N|outdated` header
  + Markdown body, then `inline_more_text` overflow
  (exact v1 words, singular at one). Count-only label
  removed; non-review events paint no inline block,
  as in v1. Test extended in
  `timeline_filters_and_collapses_pushes`.

Named deviations: toggle/filter not persisted per PR
(v1 `viewState`); no Send-to-agent selection checkbox
on inline comments, avatars, relative times; dock
header is a text row, not v1's bordered card; inline
URL parsed but not opened.

## Verification

`cargo fmt` applied (only touched files kept);
`ohmyrust audit --changed`: 0 errors, 11 pre-existing
warnings. Targeted `CARGO_BUILD_JOBS=2 cargo test --
timeline` timed out at 540s still compiling
dependencies on the shared box — no local pass
claimed; branch CI run 53055889410 queued at push
gates clippy/test. Parity vs `4dcaca7` refs not
measured in this lane.

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, checks folding/bar/glyphs and check links,
  head-copy button, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; per-PR
  viewState persistence (filter + inline toggle).

Not release-ready: unsigned, no device test.
