# r74 find: count announcers + empty-result Showing (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`find/FindBar.tsx` (count `role="status"`
`aria-live="polite"`; Showing line gated on criteria
+ searched-current + status done),
`dock/FileEditor.tsx` (file-find-count and
file-goto-hint, both polite status regions), and
`transcript/OutputView.tsx` (its count is a plain
label, no live region — left as is). The r73 remains
were other lanes' surfaces or blocked primitives, so
this lane audited the find count lines themselves:
diff and terminal counts already announce (r72 and
earlier); thread, editor, and goto did not.

## Gaps fixed

- **Thread count never announced.** v1's
  `thread-find-count` is a polite status region;
  Rune painted a bare label, so count changes
  ("3 of 41", "No results", a failure headline)
  reached no screen reader. The count now sits in
  the same wrapper shape the terminal bar uses
  (role/live/label on the row, sizing moved to the
  wrapper, truncating label inside), so the seeded
  frame paints as before.
- **Editor find count and goto hint likewise.**
  `file-find-count` (flexShrink 0) and
  `file-goto-hint` (flexShrink 1, minWidth 0) are
  polite status regions in v1; Rune's were bare
  labels. Both now announce their painted text —
  the goto hint's range error included.
- **Showing line hid empty results and painted on
  stale criteria.** v1 paints "Showing {shown} of
  {total|loaded+}" whenever criteria are set, the
  held hits are for them, and the search settled
  done — an empty result reads "Showing 0 of 0".
  Rune hid the line whenever no rows painted and
  showed it over the seeded local fold after an
  edit, where v1's searched-current gate hides it.
  The gate is now `find_showing` in `search_rpc.rs`
  beside `find_count`, same inputs v1 reads.

## Checked, already matching

- Output find count stays a plain label (v1 has no
  live region there); diff/terminal announcers
  untouched.
- Count text, colors, widths, and the seeded find
  frame's Showing line ("Showing 2 of 2" over the
  seeded page, searched-current) unchanged; the
  new states are live-only (announcements, an
  empty-result line no seeded frame holds).

## Verification

- Unit test `find_showing_matches_v1_showing_line`:
  total, loaded-plus, empty-result, and the three
  hidden states (no criteria, stale, not done).
- `cargo fmt --check` on the touched files passed.
  The targeted test run did not finish locally: it
  was still compiling dependencies when cut (runtime
  restart, then a 1200s timeout on 1.5 shared CPUs),
  so no local test/clippy result is claimed; CI on
  the branch is the gate.
- No parity re-measure; seeded frames paint the
  same count and Showing text as before.

## Remains

- The invalid field's 3px red halo
  (`field.invalidRing` rgba(224,46,42,0.18)
  outline) still has no Rune outline primitive in
  the pinned rev; owed, not approximated.
- Other kit fields outside the find/search bars
  (secret forms, dialogs, settings) still lack shell
  states; `field_shell` is there for that kit-wide
  pass, other lanes' files.
- Explorer search text mode (v1 placeholder/label
  switch to "Search text…") still absent; explorer
  lane's surface.
- Replace toggle `expanded` state: pinned Rune
  exposes `a11y_selected` but no expanded
  equivalent yet.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
