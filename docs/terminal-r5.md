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

## Owed / leftovers

- Pane key hookup: `rest::key` / the pane's line field
  still send whole lines only — `send_key` needs the
  focused-terminal branch in `src/rest.rs` (parallel-lane
  file, not touched here), claiming copy/paste/find/
  history chords first as v1 does, plus the history panel
  search field/scope/failures toggles and row pick, and
  the Settings > Storage clear row. State + wire + frames
  are landed and tested; no UI claims them yet.
- Real-kokod verification of create/list/input against the
  bundled daemon (device test still zero; fake-daemon
  frames only). `data` vs `text` is settled by v1 source.
- VT emulation: v1 `terminal/vt.ts` is a full emulator
  (cell grid, SGR colour/underline, cursor addressing,
  alternate screen, scroll regions, mouse modes + SGR
  reporting, bracketed paste, focus reporting, synchronized
  output, title/OSC). Not small, not ported: the fold
  strips ANSI, `\r` restarts the partial line, backspace
  pops, only DECCKM is tracked — full-screen programs
  (vim, TUIs) will not paint faithfully, and escape
  sequences split across output chunks are not carried
  (only split UTF-8 is). Paste bracketing, mouse reporting,
  and focus in/out bytes wait on the same emulator modes.
- `terminals.visibility` / `activity.set` votes, agent-CLI
  menu, per-tab close buttons, activity badges on
  background tabs, scrollback find, selection/copy.
- Pane resize on window resize (pane is fixed 538 today;
  resize fires for foreign-sized listed terminals).
