# r77 find: keyboard stops on find controls (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`kit/IconButton.tsx` and `kit/Button.tsx`
(`tabIndex={disabled || !onClick ? -1 : 0}`,
Enter/Space activate, `focusVisible` 2px ring),
`kit/controls.ts` (`focus: acc(0.85)`),
`kit/focusOutline.ts` (ring offset 0, or 2 on an
accent-filled primary/checked control),
`kit/SearchField.tsx` (clear circle has no
`tabIndex`: not a stop), and the find callers
(`dock/FileEditor.tsx`, `find/FindBar.tsx`,
`transcript/OutputView.tsx`, `terminal/Terminal.tsx`;
none passes `onKeyboard`). The r76 remains named
this as the next find gap: no find button or row
was a keyboard stop, the app sets no
`Cx::web_focus`, and Rune's defaults are AppKit's
(Space only, Tab visits controls only with Full
Keyboard Access).

## Gap fixed

- **No find control was reachable or activatable
  by keyboard.** A shared `kit_keyboard_stop` in
  `src/main.rs`, beside `field_shell`, now wraps
  every find-bar control that is a v1 stop:
  `focusable(enabled)`, `tab_always(enabled)` (v1
  `tabIndex 0` is unconditional), `press_on_return`
  (Enter as Space), and `focus_ring` with the kit
  ring (2px, accent at 0.85, offset 0; offset 2 on
  the primary Replace). Rune's `focus_ring` paints
  keyboard focus only, as v1 `focusVisible` does,
  so seeded frames are untouched. Disabled
  controls drop out of Tab order with no ring, as
  v1 `tabIndex -1` does. The app-wide
  `Cx::web_focus` stays unset; stops are adopted
  control by control, as v1's `tabIndex` is.
- **Editor find bar** (`src/dock.rs`): replace
  toggle, match-case/whole-word/regex options,
  prev/next (dropped with no matches), close, and
  the Replace / Replace all kit Buttons (stops
  only while matches stand; they now also carry
  `.disabled(..)` with no matches, v1
  `aria-disabled`, which the shared dock `button`
  helper never set). The SearchField clear circle
  stays a non-stop, as in v1.
- **Thread find bar** (`src/rest.rs`): prev/next
  (dropped with no hits), close, every result row,
  and the more row. The more row keeps v1's
  distinct keyboard handler via `on_key`:
  Enter/Space reveal the next page, or load more
  without raising the render cap once every loaded
  hit already shows; a click still does both.
- **Terminal find bar** (`src/rest.rs`): the ghost
  previous/next/Close kit Buttons.
- **Output viewer** (`src/output_view.rs`): the
  header IconButtons (find/wrap/copy/expand/close,
  one shared helper) and find prev/next (dropped
  with no active match).

## Checked, already matching

- No find caller passes `onKeyboard`, so Enter and
  Space run the same handler as a click everywhere
  except the thread more row, handled above.
- Clear circles (editor and thread SearchFields)
  carry no `tabIndex` in v1 and gained no stop.
- Nothing paints differently at rest or on hover;
  the ring is keyboard-focus only in both.

## Verification

- `kit_focus_ring_matches_controls` added beside
  the `field_shell` test: 2px accent-at-0.85 ring,
  offset 0, offset 2 when accent-filled, both
  themes. (Rune `El` exposes no focus-spec
  introspection to assert the stop itself.)
- `cargo fmt -- src/main.rs src/dock.rs src/rest.rs
  src/output_view.rs`, then the same with `--check`:
  passed. No local cargo check/test claimed (1.5 shared
  CPUs, 12 lanes compiling); CI on the branch is
  the gate, including that the pinned Rune exposes
  `focusable`/`tab_always`/`press_on_return`/
  `focus_ring`/`on_key` as read in its source
  (rev `8ed148e`, `crates/rune-el/src/el/focus.rs`
  and `focus/ring.rs`).
- No parity re-measure; nothing painted at rest
  changed.

## Remains

- IconButton glyphs do not light on keyboard focus
  (v1 `lit = hover || focused`, glyph to `text`
  unless active/disabled/colour-overridden). Rune
  paints hover only; lighting needs per-surface
  focused-button state (editor, thread/terminal,
  output) threaded into the glyph ink. Next find
  lane, or with the kit-wide IconButton pass.
- Kit IconButtons and Buttons outside the find
  bars still lack keyboard stops, pressed/expanded
  where owed, and the focus ring;
  `kit_keyboard_stop` and `kit_focus_ring` are
  there for that kit-wide pass, other lanes' files.
  Other kit fields likewise still lack shell
  states, `aria-invalid`, and the invalid halo
  outside the find/search bars.
- Explorer search text mode (v1 placeholder/label
  switch to "Search text…") still absent;
  explorer lane's surface.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
