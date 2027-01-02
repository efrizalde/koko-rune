# r95 find + terminal: paint residual audited, two pin deltas fixed

Judge: koko `2f5f43a` v0.5.9 = pin = refs
(`parity/r5/reference-2f5f43a/`). Parity doc
(`docs/parity-2f5f43a.md`, build `1f17aa2`): find
94.235 (94.28/94.19), terminal 94.78 (94.94/94.62).

## Paint: no in-surface geometry delta left

Pixel-diffed the CI snaps (run 53310687548) against
the refs at Δ8, per region and per colour pair:

- Find panel and terminal pane geometry land on the
  reference (eye-checked crops, light): panel, input,
  date fields, result rows, terminal header and text
  block all at ref coordinates; terminal background
  below the text is exact (0 bad pixels).
- The largest bad-pixel clusters in both frames are
  shared chrome, not these surfaces: edited-files
  card separator rows (y 505/550/595/640, ~734 px
  each, `(241,240,234)`↔`(228,227,221)` both ways)
  and composer border rows (y 750/793). Those belong
  to the transcript/composer lanes; fixing them here
  would double-claim shared paint.
- What remains inside find/terminal proper is glyph
  AA: Rune text renders thinner than v1's LCD refs
  on the text-dense rows. Ink mass is comparable
  (terminal text region 8229 vs 7757 dark px light;
  find panel 8493 vs 8892), advances/baselines align,
  so no font-size or line-height correction is owed
  from these surfaces. No parity re-measure claimed.

## Behaviour deltas vs the new pin, fixed

From `docs/v1-11d3987-delta.md`, verified in v1
source at `2f5f43a` (`dock/fileFind.ts`,
`terminal/suggestion.ts`):

- **File-find `$0` replacement vanished.** Ours
  expanded `$0`/`$00` to nothing; v1 keeps them
  literal like a reference past the last group
  (`$&` is the whole match). `expand_replacement`
  in `src/file_find.rs` now keeps `$0`/`$00`
  literal; a non-participating group still expands
  to nothing.
- **Ctrl-B/Ctrl-F ended the suggestion marker.**
  v1 `keyEndsSuggestion` keeps the marker for
  caret-only keys plus Ctrl-A/E (line ends) and
  Ctrl-B/F (one character); ours only kept A/E, so
  char-wise caret moves dropped the suggested-
  command bar. `key_ends_suggestion` in
  `src/terminal.rs` now keeps B/F too (still not
  with Alt, as v1).

Checked, already matching / not applicable:
suggestion marker survives caret keys and clears on
edit/run/history/exit (r93); blank machine name
after a shell tab (v1 `646be4a`) cannot paint here
yet — Rune sessions carry no machine name (r85
gap, still named); daemon-side find sigma folding
and per-terminal input queue arrive via bundled
kokod, no port work.

## Verification

- `replace_all_expands_capture_references_only_in_regex_mode`
  extended: `[$0][$00][$&]` → `[$0][$00][a]`.
- `suggested_command_bar_marker_matches_v1`
  extended: Ctrl-B/F keep the marker alongside
  Ctrl-A/E.
- fmt/clippy/test outcome recorded in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find + terminal
  surfaces only, no shared files touched.

## Remains

- Glyph-AA residual on both surfaces (shared text
  rendering, not these lanes); shared-chrome
  separator/composer border rows above.
- Preview find-on-page still absent (webview
  isolated world not exposed); explorer
  folder/thread-root scope absent; JS-only editor
  regex syntax (lookaround, backreferences) still
  `Bad pattern`; suggestion insert path wiring and
  machine-name tab suffix still owed.
- Not release-ready: unsigned, Grope device test
  pending.
