# Terminal r58 (viewing gate, toast timer pause, episode gap)

Lane `feat/term-r58` off merge/r56 `891b5a6` (r56
terminal/find `06ad943` merged). V1 judge
`terminal/{notify,attention,Terminal}.tsx/ts`,
`shell/toasts.tsx`, `nav/live.ts` read as text at
koko `a29d4c6`.

## Audit (behaviors §6 candidates, verified)

- `terminals.visibility`/`activity.set` votes:
  already wired — feature-gated, deduped per
  connection, failure rollback, re-sent after
  reconnect (`sync_terminal_votes`, main poll +
  focus event); local machine always shown, so
  activity stays on. Remote-machine link gate
  (background-sync shown set) is federation, owed
  there, not faked here.
- Pane resize on window resize: already wired —
  `on_layout -> resize_pane` refits the active
  grid and tells the daemon only on fitted-size
  change; background tabs fit on select.
- Agent-CLI menu: already wired — Shell/New
  terminal + `agent_clis` (available + binary,
  Cursor/Grok rule), keyboard move/pick, create
  with `[binary_path]` + kind label.
- Notifications toast surface: present (6s,
  Open terminal, OS post while unfocused, marker
  passive under the settings toggle), with three
  residual gaps below.

## Landed

- Viewing gate: the poll computed viewing as
  pane-open + visible + focused only, so with
  Settings (or Schedules, or Tasks/Usage) covering
  the pane the active tab's marker still cleared
  and its notice was suppressed. Now
  `viewing_terminal` matches v1 `viewingTerminals`:
  home page, no settings overlay, pane open,
  window visible and focused (schedules overlay
  counted as covering, as in `viewing_thread`).
- Toast timers: painted toasts aged even while
  the window was hidden and even when pushed past
  the newest three painted. Now `Toasts::tick`
  takes window visibility and ages only the newest
  `VISIBLE` while visible (v1 `reconcile` paused
  while hidden; unshown keep full duration). The
  done-quote wait is not a painted toast and still
  always runs. Hover pause owed (no stack hover
  state yet).
- Output episodes: a report after a gap of at
  least the quiet window now starts a new episode
  (v1 `attention.output`), so sparse logging
  (every quarter minute) never accumulates a
  sustained span even when the 1s quiet tick was
  paused with the window hidden. The sustained
  test now uses heartbeat-spaced reports, as the
  daemon sends them.

## Measured

Behaviour slice; seeded paint unchanged by
construction (no layout/ink change), no parity
gain claimed. Gate evidence in the lane report /
port-map row.

## Left (named, not hidden)

- Remote-machine `terminals.activity.set` link
  gate + activity following (federation lane).
- Toast hover pause + collapsed-stack paint.
- §6 rest: account-menu keyboard nav,
  blink/overline paint, cursor inactive outline,
  Ctrl+2 / Ctrl+Shift+- keyChar, composed
  Ctrl+@ / Ctrl+_, SGR-pixels deviation, machine
  submenu, menu anchor on resize; real-kokod
  create/list/input still fake-daemon only.
- Not release-ready: unsigned, no device test.
