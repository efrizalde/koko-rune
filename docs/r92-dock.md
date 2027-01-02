# r92 dock — Explorer tree keyboard navigation

Gap: the Files tree was mouse-only. Rows took clicks,
but there was no keyboard focus row at all: arrows,
Home/End, PageUp/PageDown, Right/Left expand/collapse,
Enter/Space activation, and typeahead did nothing, so
browsing a checkout without the mouse was impossible
and Enter could never open a kept (non-preview) tab.

v1 evidence (pin `4dcaca7`, read via
`gh api repos/efrizalde/koko`):

- `apps/gpuix/src/dock/Explorer.tsx` — the tree
  container (`dock-file-tree-focus`, `tabIndex: 0`,
  role `tree`) `onKeyDown`: Down/Up step clamped,
  PageDown/PageUp move a pane-height page, Home/End
  jump, Right expands a closed directory else steps
  in, Left collapses an open directory else goes to
  the parent, Enter/Space `activate(row, true)` (a
  kept tab, not the click preview; an error row
  retries its folder), and a typed character
  typeaheads within 700ms, repeating one character
  cycling its matches. Cmd/Ctrl/Alt keys return
  untouched. A click also moves the focus row
  (`activateRow`).
- `apps/gpuix/src/dock/MotionFileTree.tsx` — the
  focused row paints `t.selected` under the selected
  row's fill; rows are `treeitem`s.

Port (`src/dock.rs` only): `tree_entries` is the one
row model in paint order (seeded tree, flat search
hits, live listings unfolded under expanded dirs with
Loading / Couldn't-read / Empty state rows) and
`explorer_pane` paints from it, so keys and paint
cannot disagree. `tree_key` mirrors the v1 handler;
rows are focusable `treeitem`s in one `focus_group`
tab stop (the outline rail's pattern), the landed row
takes Rune focus and scrolls into view, and click
activation is unchanged (preview) while Enter/Space
opens kept via `open_file`.

Named deviations: Page moves v1's 280px-fallback page
of 9 rows (the Rune key handler has no pane bounds);
the focus fill paints once the keyboard has moved it,
so the initial row keeps the seeded refs' paint.

Test: `explorer_tree_keyboard_matches_v1` covers
clamping, Home/End, Page, Right/Left expand/collapse/
parent, typeahead with same-character cycling, Enter
toggling a directory and opening the seeded webhook,
modifier keys ignored, live Enter opening a kept tab,
and Space retrying an error row's folder.

Seeded scenes paint no focus fill before keyboard use,
so no parity number vs `4dcaca7` is claimed from this
lane. Not release-ready: unsigned, no device test.
