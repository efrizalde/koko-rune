# Pulls r84: inspector Details rows as Person/chip rows

Base `03dc0db`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/detail/Sidebar.tsx` (`Details`,
`Person`, `REVIEWER_CHIP`), `detail/model.ts`
(`reviewerRows`, `labelColor`), `kit/Inspector.tsx`
(`InspectorRow`), `kit/StatusChip.tsx`, `kit/tone.ts`.
Prior slice: docs/pulls-r83.md; its owed list named the
verdict card and diff/files tab first (both multi-hundred
line surfaces), so this lane took the next real visual
gap in the same detail pane: the inspector rows r68
landed as bare `Label: value` text.

## Audit

The detail pane painted reviewers as one dim line
(`Reviewers: @di · Changes requested, @bo · Requested`),
assignees and labels the same way, queue/auto-merge/
head/comments as prefixed dim text, and label colours
were dropped at parse. v1 `Details` paints each field
as an `InspectorRow` (76px secondary label column,
values wrapping beside it, min 32px): reviewers as
`Person` rows (16px avatar disc + login at 13px, no
`@`) each with a `StatusChip` for the state (changes
requested danger, approved success, requested/
commented/dismissed neutral, each with its glyph),
assignees as `Person` rows, labels as neutral chips
with a 7px dot in the label's colour (`labelColor`:
six hex digits or neutral), queue and armed
auto-merge as info chips, head as mono short sha with
the copy button, comments as the count (or `None yet`)
with a chevron.

## Landed

- `src/dock_rpc.rs`: `PrLabel { name, color }` parsed
  from `pull_request.labels[]`; `label_color` ports
  v1 `labelColor` (exactly six hex digits, a leading
  `#` reads neutral). Parse test extended in
  `pr_detail_parse_and_issues_paging`.
- `src/dock.rs`: `avatar_disc` extracted from the
  timeline headline and shared; `pr_person`,
  `pr_status_chip` (22px, radius 6, tone at 11/12%
  or the neutral wash, 14px glyph or 7px dot, words
  12/500), `pr_reviewer_chip` (v1 `REVIEWER_CHIP`
  tones/glyphs), `pr_inspector_row` (76px label
  column). Reviewers/assignees/labels/queue/
  auto-merge/head/comments now paint in that shape;
  the head-copy button and its `Copied` state ride
  unchanged inside the Head row.

Named deviations: the avatar picture arm is still
owed (letter disc paints, as in v1 until a picture
arrives; cf. r81); the commented chip glyph is the
note glyph, not v1's message glyph (no message glyph
on this surface yet); queue/auto-merge chip glyphs
are the clock/refresh glyphs standing in for v1's
queued/auto glyphs; the comments row paints the
chevron but is not yet a press target (the timeline
is already on this pane, no section to jump to);
labels still show only when the row snapshot carried
none (existing dock behaviour, not this slice).

## Verification

`rustfmt --edition 2024` applied to both touched
files. Targeted `CARGO_BUILD_JOBS=2 cargo test
pr_detail_parse_and_issues_paging` timed out at 1500s
still compiling dependencies on the shared box (no
errors in the log) — no local pass claimed; branch CI
runs 53148784281 / 53150393682 queued at push gate
clippy/test. Parity vs `4dcaca7` refs not measured in
this lane (seeded detail paints no fetched inspector
rows).

## Owed still

- Verdict card / merge-review-close actions (needs
  `assessPullRequest`), diff/files tab
  (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox, avatar picture arm, Address
  feedback (Timeline.tsx / VerdictCard audit); check
  Fix-with-agent / open-in-Koko / Actions link (r74);
  viewState section/scroll restore with the surfaces
  that paint them; issue comment box with issue
  timeline.

Not release-ready: unsigned, no device test.
