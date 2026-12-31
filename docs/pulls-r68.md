# Pulls r68: reviewer states, inspector rows, guide order

Base `ff431ce`, judge koko `4dcaca7` v0.5.8. Evidence read at
the pin: `apps/gpuix/src/pulls/detail/{Summary,Sidebar,
Reports,model}.tsx/ts`, `packages/koko-client/src/types.ts`
(`PrDetailResult`, `PullRequest`, `PrReviewer`, `PrPerson`,
`PrAutoMerge`, `PrMergeQueue`), daemon `review_guide.rs`.
Prior slice: docs/pulls-r67.md (Reports + guide recognition).

## Audit

Reports (r67) re-checked against `Reports.tsx` at the pin:
list-once-per-head, expired/blocked/busy rows, error+Retry,
empty artifact, file kinds, too-large, HTML source, capped
Markdown headings all match. Remaining deviations are the
named r67 ones (dock spacing/no bleed, static spinner glyph,
Markdown link guard follows Rune's painter, no tooltip
substrate for truncated names) — no new Reports gap found.

Concrete gaps found in the detail pane beside Reports:

1. Reviewers painted as bare `@login` list from
   `reviewers[]`; `reviews[]` states were dropped, so an
   approver and a changes-requester read identically, and
   an empty reviewer set painted nothing (v1: `None yet`).
2. Inspector fields dropped at parse: assignees, detail
   labels, auto-merge, merge queue / queue-required
   (v1 Sidebar `Details` rows).
3. Empty description painted nothing; v1 Summary always
   paints `No description provided.` with Reports under it.
   Zero comments read `0 comments`; v1 reads `None yet`.
4. Guided-review order was recognition-only and trusted
   the wire: an interleaved mechanical step, a mechanical
   step marked look-closely, or a mechanical-only/empty
   guide parsed as-is, against the daemon's stored
   contract (`review_guide.rs`: mechanical last in written
   order, never look-closely, a non-mechanical step
   required). v1 still has no Guide tab at `4dcaca7`, so
   no surface is invented; the parser now holds the order
   the future tab will paint.

## Landed

- `src/dock_rpc.rs`: `reviewer_rows` port of v1
  `reviewerRows` (one row per person, later review
  replaces in place, `reviewers[]`-only names requested,
  order changes-requested → requested → approved →
  commented → dismissed, `REVIEWER_WORDS`); parse
  `assignees`, `labels`, `auto_merge` (+ `AUTO_METHOD`
  words, unknown reads Squash), `merge_queue`,
  `merge_queue_required`, `base`. Test extended in
  `pr_detail_parse_and_issues_paging`.
- `src/dock.rs`: description placeholder; inspector rows
  in v1 `Details` order (Reviewers with state words or
  `None yet`, Assignees, Labels when the snapshot carried
  none, Queue `#n · by` / `Required for <base>`,
  Auto-merge `On · <method> · <by>` / `Off`, Head,
  Comments `None yet` at zero), files-changed after.
- `src/protocol.rs`: `parse_pr_guide` enforces the stored
  order (stable mechanical-last), clears look-closely on
  mechanical steps, and reads empty/mechanical-only as no
  guide (stale stays silent). Tests extended in
  `pr_guide_params_and_parse`.

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, timeline filters + commit collapsing, checks
  folding/bar/glyphs and check links, head-copy button,
  rename (docs/dockpr-r59.md list, unchanged).
- Reports deviations named above; Guide tab only when
  v1 ships one.
- Actions/Issues negative-cache wiring (r67 note).

Not release-ready: unsigned, no device test.
