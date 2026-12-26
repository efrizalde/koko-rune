# r45 dock/editor behavior: find/replace + go to line in the file editor

Lane `feat/dockbeh-r45` off origin/main `cf8b560`. Judge:
koko `7d6028d` (`apps/gpuix/src/dock/FileEditor.tsx` +
`fileFind.ts` + `fileFind.test.ts`, read as text).

## Verified owed first

Diff stage/unstage/discard (per-file + batch, confirm
bars) and the diff display menu already exist in
`src/dock.rs`; find-in-diff exists too. What was missing
entirely: the editor's own find bar — no `file-find`
surface, no match options, no replace, no go to line.
`⌘F` in the editor fell through to find-in-thread.

## Ported

- `src/file_find.rs` — v1 `fileFind.ts` 1:1:
  `find_matches` (case / whole-word / regex combine,
  `Bad pattern` named, zero-width terminates, 10k cap),
  `expand_replacement` (`$1`–`$99`, `$&`, `$$`, past-last
  group literal, non-participating group empty, plain
  mode literal), `replace_all_text` (uncapped),
  `parse_go_to_line` (`42`, `42:7`, `+5`/`-3`, `50%`,
  range error `Line 1 to N`), `offset_of_line` (clamped).
  Every v1 `fileFind.test.ts` case ported.
- Dock editor bar (v1 keys/geometry): `file-find-bar`
  40px row, replace toggle, field 240 (`Find`), Aa/ab/.*
  toggles (accent while on), count (`N of M`, `M+` at cap,
  `No results`, red `Bad pattern`), prev/next/close;
  replace row indented 38 with `Replace with`, Replace
  (primary), Replace all (ghost), disabled at no matches.
- Behavior: `⌘F` while the editor pane has focus opens
  the bar (short single-line selection seeds the query,
  else previous query), typing re-selects from the caret,
  Enter next / ⇧Enter previous, `⌘G`/`⇧⌘G` step with
  wrap, option toggles re-select from selection start,
  Escape closes and refocuses the editor, replace one
  advances to the next match, replace all re-selects
  from the top. Dirty derives from the buffer as usual,
  so autosave/save/conflict bars see replace edits.
- Go to line (`⌘⇧L`, v1 `file-goto-bar`): field 160
  (`42, +5, 50%`), hint `Line {current} of {total}`,
  range error stays open in red, good entry moves the
  caret and refocuses the editor, Escape closes.
- Read-only/preview/seeded: no bar, chords fall through
  (v1 mounts the editor only for editable files). A file
  switch or thread reset closes both bars; the replace
  row stays as left across files for the session (v1
  `replaceWasOpen`).
- New dependency: `regex` (std + unicode-perl/case) —
  no hand-rolled pattern engine.

## Named deviations

- Offsets are byte offsets (Rune `TextEdit`), v1's are
  UTF-16 units; both internal. Go-to-line column counts
  chars, v1 counts UTF-16 units (astral chars differ).
- Whole word is a boundary check with retry-from-inside
  (the `regex` crate has no lookaround); a match that
  only exists at a different length at the same start
  can differ from v1's lookbehind form.
- Replace edits write the buffer text directly; v1
  applies them as single native undo steps. Rune's field
  undo history for programmatic writes is not claimed.
- No scroll-to-match claim beyond the selection move:
  the field owns caret reveal, not verified on device.
- Seeded scenes untouched (bar closed by construction);
  no parity number claimed. Not release-ready: unsigned,
  no device test.
