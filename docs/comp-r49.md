# Composer r49 — Alt+Arrow queued move

Lane `feat/comp-r49`, base `origin/main`
`53e4a79` (r48 merge). Judge: koko `7d6028d`,
read as text via `gh api`
(`requests/ComposerTray.tsx` `QueuedRow`).
Picked from behaviors-r48 §4 owed list: Alt+Arrow
queued move (move buttons + `queue.move` already
landed; the keyboard path and its refocus had not).

## v1 record (7d6028d)

- Row `onKeyDown`: Alt held + `up`/`down`, gated by
  `canMoveUp`/`canMoveDown`, moves one position
  past the neighbor crossed (`moveQueued` →
  `queue.move` anchored on that neighbor). At the
  end it sits on, the key does nothing.
- A keyboard move keeps the reader on the row:
  focus returns to the move button that can still
  move it — same direction first, so repeating the
  chord walks the row to the end, then offers the
  way back. Enter/Space on a move button marks the
  same refocus (`onKeyboard`).
- Refusal: "Unable to move follow-up" error, queue
  re-read so the daemon's order wins.

## Ported

- One `move_queued` entry (optimistic swap +
  `queue.move` anchored on the crossed neighbor,
  `None`/no call at either end) now backs both
  move buttons — was duplicated inline closures
  that pushed the call even when the swap was
  gated out — and the new keyboard path.
- Queued row `on_key_preview`: Alt+Up/Down moves
  the focused row; unconsumed at the end it sits
  on (v1 pass-through). After a move, focus goes
  to `queued-move-{up,down}-{id}` by the v1 rule
  (same direction while it can still move that
  way, else the way back).
- `queue.move` refusal settles as "Unable to move
  follow-up. {reason}" (was the generic "Queue
  update failed"); re-read already restored the
  daemon's order over the optimistic swap.

## Left (named, not hidden)

- Enter/Space on a move button does not yet mark
  the v1 refocus: rune `on_press` carries no `Tx`
  and `queue_focus` does not say which button holds
  focus, so at the end of a keyboard-button walk
  focus stays wherever rune leaves a now-disabled
  button. Alt+Arrow (the §4 item) refocuses fully.
- Steer toasts, draft attachments per-thread,
  secret wash/`$NAME` chip, project-scoped create,
  queued tray sections/thumbnails/merge-order
  confirmation still owed (§4).
- Seeded scenes unchanged by construction (no
  paint change; keyboard only); no parity number
  claimed. Not release-ready: unsigned, no device
  test.
- Gate: `cargo fmt` clean; ohmyrust audit
  `--changed` 0 errors; `cargo clippy -- -D
  warnings` clean (bin; `--all-targets` OOM-killed
  under 12-lane contention, test target then
  compiled warning-free via the test run);
  `cargo test queued_alt_arrow` 1 passed
  (`queued_alt_arrow_move_swaps_anchors_and_gates_at_ends`).
  Full suite is the merge lane's CI.
