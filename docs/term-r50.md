# Terminal r50 (PTY lifecycle basics vs 7d6028d)

Base `3e9c4c7` (origin/main, r49 merged). Ref pin
`7d6028d` v0.5.1, `terminal/Terminal.tsx` +
`keys.ts`/`fit.ts`/`inputStream.ts`/`selection.ts`
read as text via `gh api`.

## Audit (PTY input/resize/tabs/find/copy)

Already landed, not re-done: raw key bytes incl.
Ctrl/AltGr/Shift+Enter/F-keys, ordered coalescing
input stream with 32 KiB frames, paste framing,
fit/resize on pane bounds, tab create/close/select,
scrollback find per keystroke + scroll, selection
(word/line/all, shift-extend) + copy chord/menu,
mouse/wheel reporting, focus reporting, visibility/
activity votes, agent-CLI menu, Paste from….

Real gaps found in the basics, all in the PTY
lifecycle a device user hits first:

- `terminal.lagged` was dropped on the floor (local
  and remote): when the daemon drops output for this
  client the pane kept painting a screen with a hole
  in it forever. v1 resets (`\x1bc`) and replays from
  a fresh subscribe.
- Reconnect replay doubled scrollback: relist marked
  sessions unsubscribed, the resubscribe replayed
  scrollback onto the lines already painted. v1
  attaches from a fresh model every time.
- Resize queued after subscribe on list/select, so
  replay drew at the old width then reflowed; v1
  `attach` fits the PTY before subscribing.
- An exited tab stayed dead forever (type `exit`,
  stare at a corpse tab, keys refuse). v1 closes the
  tab 600 ms after `terminal.exited`; closing the
  last tab opens a fresh shell. The exit line also
  read `[process exited with code N]` undimmed; v1
  prints CRLF + dim `[process exited with N]`.
- Closing the selected tab showed the next neighbour;
  v1 `select(null)` falls back to the last tab.

## Change

- `In::Lagged` wired in daemon local + remote
  notification routing; pane arm resets the session
  (`Session::reset_for_replay`: RIS + selection/find/
  carry/held-frame cleared) and resubscribes. The
  embedded login terminal does the same through its
  outbox and keeps its tab, as v1's sheet does.
- Every (re)subscribe resets first
  (`ensure_subscribed`), so reconnect/lag/subscribe-
  retry replay never doubles painted lines; pane
  size is ensured before subscribe on list, select,
  close and lag (v1 fit-before-attach).
- `In::Exited` queues a 600 ms self-close
  (`tick_exit_closes`, driven by the main poll's
  attention clock; `needs_attention_tick` covers it),
  closing through `close_tab` so the last tab
  reopens a fresh shell. Listed-dead tabs do not
  queue (v1 arms only on the notification); seeded
  scenes never close. Exit line is v1's verbatim
  bytes through the normal fold.
- `close_tab` on the selected tab selects the last
  remaining tab (v1 fallback).
- One unit test: lagged reset+replay paints once,
  reconnect relist replay paints once, close-selected
  lands on last, exited tab closes at +600 ms not
  before, last exited tab closes + creates.

Seeded terminal scenes queue no subscribe/exit, so
parity is expected unchanged; no Δ8 claim here.

## Left (named, not hidden)

- Header ✕/panel buttons still share `close_active`
  (kill session, no recreate); which of them is v1's
  dock-tab close vs panel toggle needs the dock
  chrome judge, not guessed here.
- Scrollback cap 1,000 lines vs v1 VT 24,000/6M
  chars; raising it needs a paint-cost check first.
- Ctrl+2 / Ctrl+Shift+- still send nothing (no Rune
  keyChar); SGR-pixels deviation stands.
- Agent menu "New terminal on…" machine submenu and
  Browser/Changes/PR/Review/Recap rows (r46/r47 left
  list); pasteGuard blur/hide invalidation.
- Not release-ready: unsigned, no device test.
