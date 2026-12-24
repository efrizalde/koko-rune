# Terminal r29 (vs koko `04b022b`)

Base `e694663`. Slice: behaviors-left §5 terminal votes,
per-tab close, background activity badges, pane resize,
terminal notification surface. v1 judge read at
`apps/gpuix/src/terminal/{Terminal,attention,notify,fit}.ts(x)`
+ `nav/live.ts` (checkout at `8e4c057`; terminal files
unchanged in shape at the pin per protocol types).

## Became real

- `terminals.visibility{visible}` vote: sent on connect
  (fresh connection starts visible at the daemon) and on
  every occlusion change (`Tx::window_visible` in poll +
  focus handler), feature-gated on
  `terminal.visibility.v1`, deduped per connection,
  rolled back on refusal so the next sync retries,
  re-sent after reconnect. v1 `voteVisibility`.
- `terminals.activity.set{enabled:true}`: feature-gated
  on `terminals.activity.v1`, same dedupe/rollback/
  reconnect rules. The local machine is always shown, so
  reports stay on (v1's gate only silences unshown remote
  machines under Light background sync; remote-machine
  gating is not ported, see Left).
- `terminal.activity` reports (local + remote lanes) fold
  into the v1 attention tracker: shell command ≥30s,
  program exit, or sustained output (≥20s span, ≥512
  bytes) quiet for 10s (1s tick while an episode is
  open). Unknown terminals never announce. Viewing the
  active tab (pane open, window visible + focused)
  settles silently; selecting a tab clears its marker.
- Background tab badges: Done/Failed/Idle detail word on
  inactive tabs (v1 `terminalMarker`), passive even when
  notifications are off.
- Terminal notifications surface: notices deliver as a
  6s toast with an "Open terminal" action (opens the
  thread + pane, selects the tab) plus an OS post while
  unfocused, gated by the `terminal_notifications`
  setting. OS click opens the terminal too.
- Per-tab close ✕ (16px slot, glyph 11, radius 5):
  removes the tab, queues `terminals.close`, forgets its
  marker/episode; closing the last tab creates a fresh
  shell (v1). Close glyph paints faint on inactive tabs
  instead of v1's hover-only (no per-tab hover state).
- Pane resize: screen `on_layout` refits via v1
  `fitTerminal` (CELL 7, ROW 21.5, pane/xterm padding,
  14px scrollbar) and queues `terminals.resize` only
  when the fitted size changes; create and tab-select
  use the fitted size. Seeded parity scenes never
  resize. At the 538-wide dock host this fits 68 cols
  (v1's live size), not the old fixed 69.

## Left intent-only / owed

- Remote-machine activity gating (v1 Background sync
  Light/Full `TerminalLinkGate`): reports from relay
  machines are folded if the terminal has a local tab;
  no `activity.set{enabled:false}` is sent to unshown
  machines. Needs the machines background-sync surface.
- Agent-CLI menu, terminal context-menu keyboard nav,
  blink/overline paint, Ctrl+2 / Ctrl+Shift+- encoding,
  find-bar scroll-per-keystroke: unchanged, still owed
  (behaviors-left §5).
- Real-kokod verification: fake-daemon frames only, as
  before; votes/activity need a device run against
  bundled kokod to confirm feature names on the wire.
