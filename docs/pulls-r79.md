# Pulls r79: timeline body clamp + cap footer

Base `ffd21ee`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/timeline/Timeline.tsx` (`Body`
16-line clamp, `full` footer), `timeline/useTimeline.ts`
(`full` at `TIMELINE_LIMIT`), `pulls/markdown/
footnotes.ts` (`withoutFootnotes`),
`packages/koko-client/src/pullRequests.ts`
(`isGitLabMergeRequest`). Prior slice:
docs/pulls-r78.md; its owed list named no smaller
timeline gap, so this takes the next real ones in the
same surface.

## Audit

A comment/review body painted whole however tall; v1
`Body` clamps past 16 lines to a footnote-free preview
of the first 16 behind Show more / Show less. At the
300-event held cap Rune painted only Load more, whose
press no-ops at the cap; v1 `full` adds
`Open on GitHub/GitLab/Bitbucket to read the rest`.

## Landed

- `src/dock.rs`: `timeline_body_preview` (16 lines
  whole, 17th clamps) over a faithful
  `without_footnotes` port (definitions + indented
  continuations and references out, fenced/inline code
  kept, space-before-punctuation rule); expanded event
  ids on the dock, reset on open/close/context switch
  like v1's row-local state; Show more / Show less
  ghost button under a clamped body. Footer gains the
  cap link (`pr_host_word` + `is_gitlab_merge_request`
  port; opens the detail URL in the browser), painted
  beside Load more while `has_more`, as in v1. Test
  `timeline_body_clamp_and_cap_host_follow_v1` (clamp
  boundary, footnote cases, host words, toggle/reset).

Named deviations: Rune clamps the trimmed body it
already painted (v1 passes the raw body to `Body`);
expanded state is per detail open, not per row mount,
so a filter round-trip keeps it where v1's virtual
list may drop it; same r76-r78 deviations otherwise.

## Verification

`rustfmt --edition 2024 src/dock.rs` applied.
Targeted check and ohmyrust run after the first push;
results in the lane report. Branch CI gates
clippy/test. Parity vs `4dcaca7` refs not measured in
this lane (seeded timeline bodies are short; the clamp
and cap footer paint only past 16 lines / 300 events).

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox and avatars, Address feedback
  and the comment box (Timeline.tsx, same audit);
  check Fix-with-agent / open-in-Koko / Actions link
  (r74); viewState section/scroll restore with the
  surfaces that paint them.

Not release-ready: unsigned, no device test.
