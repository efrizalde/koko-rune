# r91 dock — disk text keeps the caret in the file editor

Gap: when text from disk landed in the live editor — a
clean buffer following an external change (the 2s disk
poll / reopen-as adopt), or Reload discarding edits
after a conflict — the port replaced the whole field
(`TextEdit::new`), throwing the caret/selection to the
end and wiping undo. Reading a file an agent is editing
moved your place on every external save.

v1 evidence (pin `4dcaca7`, read via
`gh api repos/efrizalde/koko`):

- `apps/gpuix/src/dock/FileEditor.tsx` — the handle's
  `replace(text)`: "Show text that came from disk: one
  native edit of the changed span, so the caret and
  scroll stay (and ⌘Z undoes it)." It diffs with
  `textEdit`, `editInput`s only that span, then puts
  the selection back shifted: `at <= edit.start ? at :
  max(edit.start, at + edit.text.length - (edit.end -
  edit.start))`, reversed preserved.
- `apps/gpuix/src/notes/rich-text.ts` — `textEdit`:
  common prefix, then common suffix not crossing it.
- `apps/gpuix/src/dock/Explorer.tsx` — `adoptRead`'s
  shown text and `reloadBuffer`'s both land through
  `editor.current?.replace(shown)`.

Port (`src/dock.rs` only): `FileBuffer::show_disk_text`
mirrors the above on byte offsets (prefix/suffix backed
off to char boundaries), lands the text with Rune's
`replace_text_recorded` (one undo step, prior history
kept), and restores anchor/focus shifted per v1, a
caret inside the span stepping back to a char boundary
if the shift lands mid-character. `adopt_read`'s
follow-disk branch and `reload_file` call it; identical
text is a no-op, as v1's early return. The dirty-equal
adopt (disk caught up to the edits) therefore keeps
the caret untouched.

Test: `disk_text_landing_keeps_caret_and_undo` covers
a clean buffer following an inserted line (selection
shifts past it, undo/redo round-trip) and a conflict
Reload (carets inside/after the changed span shift by
its delta).

Seeded scenes hold no live buffer, so no parity number
vs `4dcaca7` is claimed from this lane. Not
release-ready: unsigned, no device test.
