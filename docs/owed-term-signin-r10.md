# Round10 owed: terminal selection/copy/find, mouse wiring, sign-in + persistence

Lane `feat/owed-term-signin-r10`, 2026-12-24. v1 pin
re-verified at lane start: koko main still
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3,
ls-remote), so no refs/kokod bump owed. Behaviour
ported from v1 source at that pin
(`terminal/{selection,keys,Terminal}.ts(x)`,
`usage/{fillMode,UsagePage}.ts(x)`,
`shared/lib/providerUsage.ts` `staleFix`,
`problems/actions.ts` `sign_in`).

## Selection / copy / find

- Selection model (`src/terminal.rs`, v1
  `selection.ts`): anchor/head by grid-row identity
  (evicted row selects nothing), column spans per paint
  row, selected text across rows in either drag
  direction, soft-wrapped rows joined without a newline,
  trailing never-written cells trimmed (typed spaces
  stay), wide-glyph trailing-cell drags keep the whole
  character. Double click = word (xterm separators),
  triple = logical line across wraps, shift-click
  extends, select-all = every row. v1's two selection
  tests mirrored.
- Paint: accent-tint overlay per row (dark 16% / light
  24%); seeded scene has no selection, unchanged.
- Copy chord (⌘C / Ctrl+Shift+C) writes the selection
  through Rune `Tx::copy_then`; empty copies nothing,
  failure names itself in the notice pill, success is
  silent (v1). Typing into the shell clears the
  selection (v1). Latest chord scrolls to the last row.
- Find chord opens the v1 search bar (field, `No match`
  / `Line N`, ↑/↓, Close, Enter steps, Escape closes
  back to the screen). Search is v1 `find`: case-folded
  substring over scrollback rows, wrapping both ways,
  fresh query from the top. Live re-search rides the
  frame tick (no `Tx` there), so the match wash + label
  move per keystroke and scrolling to the match rides
  Enter/prev/next — deviation from v1's scroll-per-
  keystroke, named. Match row carries a light accent
  wash (v1 only scrolls; this pane paints all
  scrollback, so the hit needs a mark).

## Terminal mouse wiring

The pane handlers do carry pointer coordinates in this
Rune pin (`on_drag` local x/y + clicks + `Tx::button`/
`mods`, `on_wheel`, `on_pointer_move_local`); the
round9 "no pointer coordinates" note was stale.

- Row drags: tracking programs (9/1000/1002/1003) hear
  down/move/up at the cell, secondary + middle buttons
  included (`pointer_buttons`); shift overrides to text
  selection (v1), ⌘ never reports. Drag travel over
  the 21px row pitch reaches other rows from the
  captured row (v1 capture semantics). Selection
  columns round (v1 `column`), mouse columns floor
  (`mouseColumn`), cell 7.2px.
- Hover motion reports under any-motion tracking
  (1003) with no button held.
- Wheel over the whole screen: tracking reports
  buttons 64/65 one per accumulated notch (precise by
  row height, line deltas by 20px, cap 20, remainder
  kept); alternate screen without tracking turns the
  wheel into cursor keys (v1 softening + cap); shift
  or plain scrollback declines and the pane scrolls.
  Rune's content-delta sign flips to v1's deltaY once,
  in `send_wheel`.
- Encoding fixes to v1 `terminalMouse`: legacy release
  is code 3, cells past 223 report nothing (was
  capped), X10 drops modifier bits and reports presses
  only.
- Deviations: paint rows are history + screen (v1
  paints screen only under tracking), so reports from
  history rows clamp to the screen top; SGR-pixels
  (1016) reports cell coordinates, not pixels; no
  right-click context menu yet (Find/History/Copy/
  Explain/Fix/Paste/Latest menu owed); explain/fix
  staging still claimed-only.

## Sign-in + fill/tab persistence

- Signed-out limit cards paint the v1 `Sign in` action
  last in the card (`staleFix`: only `signed_out`,
  provider + instance). The account sheet
  (`useAccountLogin`: browser/pasted-code/terminal) is
  not ported yet, so the press takes v1's own fallback
  for an unrunable sheet — Settings > Accounts
  (`openSettingsTab('accounts')`) — with the provider
  preselected where the accounts pane knows it
  (codex/claude-code/cursor/antigravity). Never a dead
  button; the sheet itself remains owed.
- Fill mode + Usage/Limits tab persist device-locally
  (`usage-prefs.json` beside `notify-prefs.json`, v1
  key spellings `fill-mode`/`tab`, tolerant parse,
  desktop defaults remaining/Usage). Loaded live-only
  at startup like notify prefs, so seeded snaps keep
  defaults and never write the file; changes save
  immediately, failure named in the notice pill (v1
  swallows the save error; the choice holds this run
  either way).

## Verification

Unit tests: selection across rows both directions,
wide glyph, word/line/all, find wrap/backwards,
legacy/X10/wheel/alt-arrow mouse bytes through the
ordered input stream, copy/find/select-all/latest
chords + find-bar tick/step, usage-prefs round-trip +
junk fallback, `stale_fix` gating. Seeded scenes
unchanged by construction (no selection/find/sign-in
painted, prefs unloaded), no Δ8 claimed. Not
release-ready: unsigned build, no device test.
