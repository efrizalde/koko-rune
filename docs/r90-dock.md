# r90 dock — Enter indent + bracket/quote pairing in the file editor

Gap: r89 ported Tab/Shift-Tab and named the rest of v1
`codeKeyEdit` as a separate gap. The live file editor
still let Enter, Backspace, and bracket/quote keys fall
through to the native field: Enter dropped the line's
indent, openers never paired, closers never stepped
over, and Backspace between a pair left the closer.

v1 evidence (pin `4dcaca7`, read via
`gh api repos/efrizalde/koko`):

- `apps/gpuix/src/dock/codeEditing.ts` — the `enter`,
  `backspace`, and character branches of `codeKeyEdit`:
  Enter keeps the line's indent (cut at the caret when
  it sits inside the indent), adds one unit after an
  opener or a Python block's `:` (`.py`, any case), and
  splits an opener/closer pair onto three lines with
  the caret on the middle one; Backspace between a
  pair deletes both sides; typing a closer over itself
  steps over it unless the quote is escaped; an opener
  wraps the selection (quotes refuse a multi-line one)
  or auto-pairs at a caret when what follows is
  whitespace, a closer, `;`, `,`, `.`, `:`, or nothing —
  quotes also refuse a word character, backslash, or
  the same quote before the caret. `null` lets the
  native key run.
- `apps/gpuix/src/dock/FileEditor.tsx` — `INTERCEPT`
  takes tab/enter/backspace and the bracket/quote keys
  with no cmd/ctrl/alt, and passes the file `path` for
  the Python rule.

Port (`src/dock.rs` only): `typing_edit` mirrors the
above on byte offsets (Rune `TextEdit` anchor/focus);
the editor pane's existing `on_key_preview` (r89)
widens from plain Tab to Enter/Backspace and single
bracket/quote `Key::Text` chars, still only while
`tx.focused() == Some("dock-file-input")` and no
cmd/ctrl/alt, so find, goto, and header controls keep
native keys. Unit still comes from `buffer.base`; the
path is `dock.file_path`. A `None` edit falls through
to the native key, as v1's `null`.

Named deviation: v1 skips interception while an IME
composition is active (`selection.composing`); Rune's
`TextEdit` exposes no composing state at the pinned
rev, so the same limitation r89's Tab already had
applies here.

Test: `typing_matches_v1_code_editing` covers Enter
indent/opener/pair-split/caret-in-indent/Python colon,
pair Backspace and its fallthroughs, closer type-over
with the escaped-quote refusal, selection wrap with
the multi-line quote refusal, and caret auto-pair
gating (free-after, apostrophe after a word).

Seeded scenes hold no live buffer, so no parity number
vs `4dcaca7` is claimed from this lane. Not
release-ready: unsigned, no device test.
