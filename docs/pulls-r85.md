# Pulls r85: state pill for every state

Base `6a8738a`, judge koko `4dcaca7` v0.5.8 (= pin).
Evidence read at the pin via `gh api`:
`apps/gpuix/src/pulls/detail/Heading.tsx`
(`StatePill`), `detail/Sidebar.tsx` (audit).
Prior slice: docs/pulls-r84.md; its owed list named
the verdict card and diff/files tab first (both
multi-hundred line surfaces needing substrates Rune
does not have yet — `assessPullRequest`, the Actions
page for the checks link, agent repair dispatch for
Fix-with-agent), so this lane took the next real
visual gap in the same detail pane: the state pill
only painted for merged pull requests.

## Audit

v1 `StatePill` paints for every loaded state: the
word is Draft when `is_draft`, else Open / Merged /
Closed by state; open (non-draft) is green ink on a
12% green wash, merged purple on 12%, draft/closed
secondary ink on a 7% ink wash; h20, radius 6, the
pull-request glyph at 13px, the word at 12/500.
Rune painted that pill only for MERGED (the #2439
slice) and read every other state as meta text
(`Open · #12`, `Draft · #12`, `Closed · #12`), so an
open pull request — the common case — had no pill
and a different meta shape from a merged one.

## Landed

- `src/dock.rs`: `pr_state_word` ports the v1
  word/tone decision exactly (draft wins the word;
  tone green only for non-draft OPEN, purple for
  MERGED, secondary otherwise; no state loaded, no
  pill), `pr_state_pill` paints it in the merged
  pill's existing geometry. The meta line now keeps
  just `#n` whenever a state has loaded, as it
  already did for merged; the pre-load
  `Pull request #n` fallback is unchanged, and
  seeded scenes (no fetched detail) paint no pill.
  Assertions added beside the avatar-disc ones in
  `timeline_body_clamp_and_cap_host_follow_v1`.

Named deviations: no pop/swap motion on a state
change (v1 `useCountPop`/`SwapOnChange`; no motion
substrate on this surface, cf. r84); the pill sits
under the title where the merged pill already sat,
not on v1's repo-badge heading line (existing dock
heading shape, not this slice); secondary ink is
the dock's `dim(0.72)` standing in for v1
`textSecondary`.

## Verification

`rustfmt --edition 2024` applied to `src/dock.rs`.
Targeted test run and branch CI results are in the
lane report. Parity vs `4dcaca7` refs not measured
in this lane (seeded detail paints no fetched
state, so no pill paints there).

## Owed still

- Verdict card / merge-review-close actions (needs
  `assessPullRequest`), diff/files tab
  (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox, avatar picture arm, Address
  feedback (Timeline.tsx / VerdictCard audit); check
  Fix-with-agent / open-in-Koko / Actions link (r74,
  needs the Actions page / repair dispatch);
  viewState section/scroll restore with the surfaces
  that paint them; issue comment box with issue
  timeline; labels chips still suppressed when the
  row snapshot carried labels (r84 note).

Not release-ready: unsigned, no device test.
