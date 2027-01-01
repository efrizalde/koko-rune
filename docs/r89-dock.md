# r89 dock — Tab / Shift-Tab indent in the file editor

Gap: the live file editor had no Tab handling at all, so Tab fell
through to the native field (focus move / literal tab) instead of
v1's code-editor indent.

v1 evidence (pin `4dcaca7`, read via `gh api repos/efrizalde/koko`):

- `apps/gpuix/src/dock/codeEditing.ts` — `indentUnit` (tab when most
  indented lines start with one; 4 spaces only when no 2-space step
  appears; else 2; sampled over the first 200k) and the `tab`
  branch of `codeKeyEdit` + `indentLines`: Shift-Tab outdents the
  touched lines, Tab indents them when the selection spans lines
  and otherwise replaces the selection with one unit; a selection
  ending at a line start leaves that line out; blank lines inside a
  multi-line indent stay blank; outdent with nothing to remove
  returns `null` so the native key runs.
- `apps/gpuix/src/dock/FileEditor.tsx` — wires `codeKeyEdit` on the
  editor keys and memoizes `indentUnit(initial)`, so the unit comes
  from the text as read, not the live buffer.

Port (`src/dock.rs` only): `indent_unit` + `tab_edit` mirror the
above on byte offsets (Rune `TextEdit` anchor/focus); the editor
pane's existing `on_key_preview` takes plain Tab / Shift-Tab only
while `tx.focused() == Some("dock-file-input")`, so find, goto, and
header controls keep native Tab. Unit is read from `buffer.base`
(the text as read). Outdent with nothing to remove returns false
and falls through, as v1's `null`.

Not ported here: the rest of `codeKeyEdit` (Enter keeps indent,
bracket/quote pairing, pair backspace) — separate gap.

Test: `tab_indent_matches_v1_code_editing` covers unit detection,
caret/single-line Tab, multi-line indent with blank lines,
selection ending at a line start, Shift-Tab outdent with caret
clamp, and the nothing-to-remove fallthrough.
