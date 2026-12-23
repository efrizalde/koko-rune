# R5 terminal PTY wiring — record

rust-anything: v1 `b482d8f` is judge. Lane 1 had no v1
checkout on this machine, so the protocol was recorded from koko-v2's
judge-derived types (`koko-protocol/src/dock/terminal.rs`,
re-declared from v1 `methods.rs`) and the v2 shell's terminal
actions (`apps/koko/data/src/shell_ui/dock_actions.rs`,
`koko-client/src/link/`), then ported piece by piece.
Gate: fake-daemon frame tests + state unit tests + ohmyrust.

## Recorded

- `terminals.list{thread_id?}` -> `{terminals:[TerminalInfo]}`
  (`id, thread_id, cwd, cols, rows, title, alive, exit_code,
  created_at`); blank/duplicate ids drop, buffers survive a
  re-list, a vanished active falls back to the first tab.
- `terminals.create{thread_id?, cols, rows}` -> `TerminalInfo`.
  v2 shell creates 100x24; here cols are pane-derived (538
  pane, 24 leading pad, mono 12 ~7.2px cell -> 69 cols),
  rows 24. The tab appears only when the daemon answers.
- `terminals.subscribe{terminal_id, replay:true}` once per
  listed/created terminal (subscribe-on-list); refusal clears
  the mark so the next list re-asks. Reconnect re-lists while
  the pane is open and replay rebuilds scrollback.
- `terminal.output{terminal_id, data}` streams base64 PTY
  bytes; split multi-byte chars carry across chunks, invalid
  bytes decode lossily. `terminal.exited{terminal_id,
  exit_code}` and activity `kind:"exited"` settle the tab
  (`[process exited with code N]`, once); other activity
  kinds carry no text and are ignored.
- `terminals.input{terminal_id, data}`: base64 bytes (lane 1:
  typed line + `\r`). Lane 2 read v1 source: `data` is
  canonical, the v2 shell's `text` alias was its own
  invention (see raw lane below).
- `terminals.resize{terminal_id, cols, rows}`: a listed
  terminal holding another size is resized to the pane size
  when shown; create already asks pane size.
- `terminals.close{terminal_id}`: tab removed immediately
  (v2 behaviour); a refusal is named in the pane and the
  next list restores the tab.
- `terminals.history.list{thread_id?, limit:100}` ->
  `{entries:[{display_command, exit_code}], total, cap}`;
  history panel paints entries (failures red), the recorded
  empty copy, or the named error.
- Failure states: list/create/subscribe/input/resize/close/
  history RPC errors settle named in the pane, session
  stands; transport loss mid-request settles
  connection-lost (input line restored to the box). Loading
  ("Starting terminal…") and empty ("No terminal yet. Press
  + to start one.") states paint live; the seeded snap scene
  is unchanged (one `zsh` tab, recorded lines, no dialling).

## Landed (feat/r5-terminal)

- `src/terminal.rs`: protocol shapes, base64 codec, session
  state + line fold, outbox/settle enums, unit tests.
- `src/daemon.rs` (minimal shared additions):
  `Command::Terminal` / `Event::Terminal`, one
  `run_terminal` RPC leg with in-flight connection-lost
  settle, `terminal.output/exited/activity` notification
  folding, fake-daemon session test.
- `src/rest.rs`: terminal pane on live sessions (tabs,
  error/loading/empty/exited states, history entries,
  Enter/Run input); palette "Open terminal" lists the open
  thread's terminals.
- `src/main.rs` (minimal): module, event fold (input-line
  restore), reconnect re-list, outbox drain in `poll`.

## Recorded + landed (feat/r5-terminal-raw)

v1 source read directly this lane (`gh api` at `b482d8f`:
`apps/gpuix/src/terminal/keys.ts` + `keys.test.ts`,
`history.ts`, `inputStream.ts`, `Terminal.tsx`,
`settings/Storage.tsx`, `crates/koko-protocol/src/methods.rs`
terminals section):

- `terminals.input{terminal_id, data}` confirmed canonical:
  v1's input stream sends base64 `data`, never a `text`
  alias (that was a v2-shell invention). One ordered stream
  per terminal: bytes queue, one write in flight, queued
  bytes ride the next frame, frames cap at 32 KiB
  (`MAX_INPUT_FRAME`); a failed write drops queued bytes
  and toasts.
- `terminalKey` = xterm.js 6.0.0 bytes (macOptionIsMeta
  off): ⌘ never reaches the shell; Ctrl+letter control
  bytes; arrows/Home/End `ESC [ 1;{mod} X` modified,
  `ESC O X` in application-cursor mode; Insert/Delete/F5+
  tilde forms, F1-F4 SS3; Backspace `\x7f` (Ctrl `\b`,
  Alt ESC-prefixed); Tab `\t`, Shift+Tab `ESC [ Z`;
  Shift+Enter `\n` (#495), Alt+Enter `ESC \r`; Shift+
  PageUp/Down send nothing (viewport scroll); Ctrl+Shift+
  letter sends nothing (copy/paste/find/history chords are
  claimed first); Windows AltGr (Ctrl+Alt+composed) types
  the character. Ported as `terminal::key_bytes` onto Rune
  `KeyEvent` (⌘/Super = `mods.logo`); Rune has no
  `keyChar`, so Ctrl+2 (v1 `@` -> NUL) and Ctrl+Shift+-
  (v1 `_` -> `\x1f`) send nothing — the composed Ctrl+@ /
  Ctrl+_ still encode. `Terminals::send_key` queues onto
  the outbox coalescing into a trailing unsent frame
  (32 KiB cap, order preserved through the one daemon
  leg); DECCKM (`CSI ?1h/l`) is tracked in the output fold
  so arrows encode against the program's mode.
- History search is the panel's `terminals.history.list
  {query?, thread_id? (project scope, the default),
  failures_only, limit:100}` re-asked on query/scope/
  failures change (120 ms debounce, Enter inserts without
  running, Shift+Enter/Run runs, footer `total of cap
  kept`). Landed as panel state + asks + `pick_history`
  (insert strips newlines to spaces, run appends `\r`,
  v1 `insertText`/`runText`); entries now carry `command`
  beside `display_command`, answers carry total/cap.
- History clear exists in protocol
  (`terminals.history.clear{}` -> `{cleared}`) but the v1
  pane has no clear button: it lives in Settings > Storage
  behind a confirm (`Clear history` -> `Clear all`/`Keep`,
  disabled at total 0). Landed as `clear_history()` +
  settle fold; the Storage row UI is settings-lane work.
- `src/daemon.rs` minimal: `HistoryClear` settle arm,
  `Input` settle carries `restore`, fake-daemon frames for
  raw input (`\x03 ESC [ A`), search ask, and clear.

## Landed (feat/r5-termhook)

Pane key hookup + history panel fields, closing the seam
above. v1 `Terminal.tsx`/`keys.ts`/`history.ts` at
`b482d8f` re-read for the claim order:

- The screen is the keyboard host (v1 `tabIndex={0}` role
  textbox): `focusable` + `on_key_preview` in
  `rest::terminal_view`, so click focuses it and keys
  preview before the line field edits. Palette "Open
  terminal" focuses the screen (v1 focuses the host on
  attach). Focus-within (`term_focused`) makes the root
  chords yield: ⌘F stays the terminal's and the palette
  chords (Ctrl+\\, Alt+←, Ctrl+Shift+U/A/C) do not steal
  shell keys while it holds focus; ⌘K stays global.
- `terminal_key` claims v1's terminal commands first
  (`terminalCommand` + select-all: ⌘C/V/F/End mac,
  Ctrl+Shift+C/V/F/End off mac, ⇧⌘H/I/X history/explain/
  fix, ⌘A / Ctrl+Shift+A select-all), then sends raw
  bytes via `send_key` — Ctrl-C/D/Z, arrows (DECCKM),
  Tab, Backspace, text reach the daemon from the pane.
  History and paste are real (paste: `Tx::read_clipboard`
  -> `paste_bytes`, newlines to CR; bracketed paste waits
  on VT modes). Copy/find/latest/explain/fix/select-all
  are claimed but have no surface yet (selection +
  scrollback find, below). ⌘/Super never reaches the
  shell; Shift+PageUp/Down stay unconsumed for viewport
  scroll. A dead session swallows shell keys; no session
  or the seeded scene leaves typing in the line box,
  whose stranded/restored line still runs on Enter.
- History panel is v1's palette: search field (120 ms
  debounce in `Rest::tick`, autofocus on open), scope
  toggle (This project/All projects), Failures toggle,
  Close, badge (`exit N`/`exit unknown`/`running`) +
  meta (project · folder · when · masked) rows, click
  inserts, Run runs, ↑↓ highlight (reset on open/answer),
  Enter insert / Shift+Enter run / Escape close with
  focus back to the screen, footer `total of cap kept`,
  v1 empty copy (`No commands match.` under a filter).
  Entry meta fields (`project_name/cwd/secret_like/
  started_at/finished_at`) now parse in `parse_history`.
- The `dead_code` expects marking this seam are gone,
  including `clear_history`/`Out::HistoryClear`: the
  Settings > Storage clear row landed feat/r5-setdepth
  and calls `clear_history` from `src/settings.rs`.
- Seeded terminal scene unchanged by construction (panel
  closed, screen unfocused, same geometry): snap Δ8 vs
  b482d8f refs not re-measured this lane.

## Parity (feat/terminal-parity-062)

Against `parity/r5/reference-62b5248/` (v1 62b5248):
header label 13/500 on the ref ink span, screen text
x759 at ~0.70 ink alpha, header hairline at y92 wash
0.04, pane card edge top/right/bottom only (left is the
content pane's divider column). Whole-frame Δ8 light/dark
92.91/92.75 -> 93.25/93.13 (mean 92.83 -> 93.19), local
CPU painter, snaps `parity/terminal{,-dark}.png`
refreshed; pane eye-checked v1-like vs ref, remaining
whole-frame delta is mostly transcript wrap/sidebar
glyphs outside the pane.

## Wrap + clear-screen marks (feat/terminal-vt-marks)

Exit marks landed feat/delta-49f-rest (OSC 133 C/D stamped
on the command line, alternate-screen marks ignored); the
owed remainder was wrapped-command first-row/reflow and
cleared-line mark removal. Recorded from v1 `49fe014`
`terminal/vt.ts` + `vt.test.ts` + `width.ts` via `gh api`
contents, ported into the line fold (`src/terminal.rs`),
marks only, no VT emulator:

- Soft-wrap rows at the PTY width (`Line.wrapped`, v1
  `wrapped`): printing past the last column continues on
  a continuation row, wide chars (v1 double-width ranges)
  straddling the edge wrap whole, DECAWM (`CSI ?7h/l`)
  off overwrites the last cell. `C` walks wrapped rows up
  so a wrapped command marks its first row, whether `C`
  lands on the blank output row or on a wrapped partial
  row; continuation rows never carry the mark. Reflow to
  a new width rejoins wrapped groups and re-wraps with
  the mark staying on the first row (v1 resize case
  10 -> 20 -> 8 mirrored in tests); the pane-size resize
  of a foreign-sized listed terminal is the caller, the
  partial (cursor) row is left out as in v1.
- Erase display/line mark removal (v1 `eraseDisplay` /
  `eraseLine` / `resetLine`): the fold's screen window is
  the last `rows - 1` completed lines plus the partial
  row, history above it. `CSI 2J` (selective `?2J` too)
  clears the screen rows' text and exit marks, history
  keeps both; `CSI 3J` drops history only, screen marks
  stay; `CSI 1J` clears screen rows above the cursor and
  the cursor row's text, its mark surviving; `CSI 0J`
  erases from the cursor at the partial's end, a no-op
  in the fold. `CSI 2K`/`1K` clear the cursor row's text
  but keep its mark, unlike `2J` — v1's distinction.
  Erases inside the alternate screen never touch
  scrollback. A pending command erased by `2J` stamps
  nothing (v1 keeps the blanked row object, so a finish
  can stamp a blank/retyped row; the fold drops it).
  RIS (`ESC c`) now also clears scrollback/marks, v1
  full reset.
- Seeded terminal scene unchanged by construction (seed
  lines under the 69-col wrap, no marks, no erases);
  local CPU-painter snap Δ8 vs `reference-49fe014`
  terminal refs 94.00 light / 93.78 dark, the same as
  the pre-lane worst5 numbers — no regression. Committed
  `parity/terminal{,-dark}.png` not refreshed (local
  painter differs from the CI snaps).

## Owed / leftovers

- Copy/find/latest/explain/fix/select-all surfaces:
  chords claimed in the pane, nothing behind them yet —
  selection/copy and scrollback find wait on the VT
  emulator / selection model.
- Real-kokod verification of create/list/input against the
  bundled daemon (device test still zero; fake-daemon
  frames only). `data` vs `text` is settled by v1 source.
- VT emulation: v1 `terminal/vt.ts` is a full emulator
  (cell grid, SGR colour/underline, cursor addressing,
  alternate screen, scroll regions, mouse modes + SGR
  reporting, bracketed paste, focus reporting, synchronized
  output, title/OSC). Not small, not ported: the fold
  strips ANSI, `\r` restarts the partial line, backspace
  pops, and tracks only DECCKM/DECAWM, the alternate
  screen, OSC 133 marks, soft-wrap rows, and erase
  display/line within a screen-window approximation
  (cleared rows collapse instead of staying blank, no
  cursor addressing, so `0J`/`0K` erase nothing and a
  redraw after cursor-up repaints as new lines) —
  full-screen programs
  (vim, TUIs) will not paint faithfully, and escape
  sequences split across output chunks are not carried
  (only split UTF-8 is). Paste bracketing, mouse reporting,
  and focus in/out bytes wait on the same emulator modes.
- `terminals.visibility` / `activity.set` votes, agent-CLI
  menu, per-tab close buttons, activity badges on
  background tabs, scrollback find, selection/copy.
- Pane resize on window resize (pane is fixed 538 today;
  resize fires for foreign-sized listed terminals).
