# Terminal r86 (history panel announcer)

Lane `feat/r86-terminal` off `5829d3a` (judge
koko `4dcaca7` v0.5.8 = pin). r85 left no named
terminal gap, so this picks the next real
divergence found auditing the surface against
v1. Evidence: v1 `apps/gpuix/src/terminal/
history.ts` (`historySpoken`, `HISTORY_LIMIT`),
`history.test.ts`, and `Terminal.tsx` (the
`terminal-history-announcer` live region,
`historySettled !== historyKey` pending,
`historyEmpty`) read as text at `4dcaca7`. The
announcer is zero-size and out of flow, so no
parity snap; terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs`, `src/rest.rs`)

Rune's history panel painted the search field,
toggles, badge/meta rows and footer, but had no
screen-reader announcer at all: searching or
filtering to Failures spoke nothing, and there
was no pending state to keep a stale count from
standing for the new filter. V1 speaks through
a polite live region:

- `history_spoken` ports v1 `historySpoken`
  exactly: browsing (no query, no Failures) and
  a failed read stay silent; a pending read
  speaks `Searching command history.`; a settled
  empty read speaks the panel's empty text; a
  settled read names only loaded rows (`1
  command matches “git”.`, `2 failed commands
  match “git”.`), and a full 100-row page adds
  `Showing … More may be available.` JS trim
  whitespace (U+FEFF in, U+0085 out) on the query.
- Pending is tracked as unsettled panel asks
  (`history_asks`, settled by each
  `In::History` answer in order, so two asks out
  stay pending past the first answer), matching
  v1 `historySettled !== historyKey` for the
  panel's own reads. The staging ask
  (`AskHistory`, explain/fix) never touches it.
- The panel mounts the zero-size polite
  `terminal-history-announcer` (the shared
  `spoken::announcer`, v1 role status / aria-live
  polite) over the live field text, pending also
  while the 120 ms debounce has not yet turned
  the typed query into an ask, with v1's
  `historyEmpty` text. Panel geometry unchanged.

Test: `history_announcer_matches_v1` (v1's
spoken cases verbatim, pending across two
unsettled asks and an error settle).

## Verification

- `rustfmt --edition 2024` on the touched files,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push (results recorded
  in the lane report; CI is the heavy gate).

## Left (named, not hidden)

- The suggested-command bar (v1 `suggestion.ts`
  + `terminal-suggestion`) is still absent: no
  marker registry, no bar, no key-ends clearing.
  It needs the transcript insert path threaded
  through, so it is its own slice.
- Notice naming has no machine name to append
  (r85). Dark glyph-weight AA (shared text);
  header icon fringe (dock paint). SGR
  blink/overline unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
