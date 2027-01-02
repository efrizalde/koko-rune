# Terminal r93 (suggested-command bar marker)

Lane `feat/r93-terminal` off `7a05503` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/suggestion.ts` +
`suggestion.test.ts` and `Terminal.tsx` (bar,
key/paste/history/exit clearing) read as text at
`4dcaca7`. The bar paints only while a suggestion
stands, so no seeded parity scene changes.

## Gap fixed

The residual named since r86: no marker registry,
no bar, no key-ends clearing. A suggested command
inserted at the prompt un-run now stands marked
until the person edits or runs it, as v1.

- `Terminals` carries the registry (v1
  `suggestion.ts` map, keyed by terminal id so an
  insert arriving before its tab lists still
  marks): `note_inserted_suggestion` notes or
  replaces per terminal, `suggestion_for` reads,
  `clear_suggestion` drops. Nothing here sends
  input; the insert path types the line itself.
- The pane paints v1's `terminal-suggestion` bar
  above the secret-hold bar while the active
  terminal runs with a marker: "Suggested command
  at the prompt, not run. Edit it, or press Enter
  to run it." (12px, px8 py6, bottom rule).
- Clearing matches v1: a key that edits or runs
  the line ends it (`key_ends_suggestion`:
  Left/Right/Home/End/PageUp/PageDown and
  Ctrl-A/Ctrl-E keep it; typing, Enter,
  Backspace, Tab, history recall, Ctrl-C end it),
  paste and Paste-from clear before sending, a
  history pick clears, `terminal.exited` clears,
  and closing the tab forgets it.

Test: `suggested_command_bar_marker_matches_v1`
(note/replace/per-terminal, caret + Ctrl-A/E keep,
typing/Enter/Backspace/Tab/Up/Ctrl-C end, history
pick clears, exit clears, dead terminal paints no
bar).

## Verification

- `rustfmt --edition 2024` on the touched files,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push (result recorded in
  the lane report; CI is the heavy gate).

## Left (named, not hidden)

- The transcript insert path itself (v1
  `RunCodeAction` / `insertInTerminal`: Run and
  Insert buttons on shell code blocks, reusable
  shell-terminal pick, prompt wait) is still
  absent, so nothing notes a suggestion yet; that
  is the transcript surface's slice, and it now
  has the registry + bar to note into.
- Notice naming has no machine name to append
  (r85). Dark glyph-weight AA (shared text);
  header icon fringe (dock paint). SGR
  blink/overline unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
