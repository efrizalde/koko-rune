# r84 find: editor find options/replacement survive close (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`dock/FileEditor.tsx` (find state + `closeFind` +
handle `find`) and its caller in `dock/Explorer.tsx`
(`<FileEditor key={key} …>`). The r83 remains are
still blocked/dock-wide (preview find-on-page needs
a Rune webview API; folder/thread-root scope), so
this lane audited the editor find bar against v1
and found a smaller real gap in find's own surface.

## Gap fixed

- **Close wiped match options and replacement.**
  In v1, `find` (query/index/count/error) is one
  state and `options` (Match case / Whole word /
  Regex) plus `replacement` are separate component
  state: `closeFind` only nulls `find`, so closing
  and reopening the bar on the same file keeps the
  toggles and the replacement text, with a fresh
  query (selection seed, else empty — `previous`
  is null after close). Ours dropped the whole
  `FileFind` on close (button and both Escapes),
  resetting toggles and replacement every time.
  Now `FileFind` carries an `open` flag and
  `close_file_find` clears query/count/error/focus
  only; reopening restores options/replacement with
  a fresh query, ⌘F while open still keeps the
  standing query, and ⌘G falls through while
  closed. The bar paints only while open.
- **File switch still resets, as v1.** v1 remounts
  the editor per buffer key (`key={key}`), so
  options/replacement reset on another file; our
  `switch_file`/reset still drop the struct. The
  replace-row open state already persisted across
  files (v1 module-level `replaceWasOpen`).

## Checked, already matching

- Selection seeding (<200, single line), count and
  `Bad pattern` error, replace one/all, go to line,
  option/replace tooltips, and the clear circle
  already follow v1; not redone.
- Seeded scenes never open the editor find bar, so
  seeded frames are untouched. No parity
  re-measure; live surface, no seeded frame.

## Verification

- Extended `editor_find_replace_and_goto_follow_v1`:
  close keeps whole-word+regex and replacement,
  query empties, ⌘G falls through while closed,
  reopen restores options/replacement with an empty
  query, ⌘F while open keeps the query.
- fmt/clippy/test outcome recorded in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/dock.rs` + this doc).

## Remains

- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Explorer folder/thread-root scope (and with it
  per-thread feature gating) still absent.
- Not release-ready: unsigned, Grope device test
  pending.
