# Composer r52 — delivery menu + ⌘↵ steer chord

Lane `feat/comp-r52`, base `origin/main`
`30853b7` (r51 merge). Judge: koko `7d6028d`
= pin, re-verified latest main at lane start
(`gh api` main = `7d6028d…`), read as text
(`composer/DeliveryPicker.tsx`, `Composer.tsx`
submit/key handling, `composer/sendAdvance.ts`).
Picked from the r50/r51 owed tail: the delivery
pill flipped mode on press instead of v1's menu
+ icon-only rest state, and the ⌘↵ chord was
missing. Audit of the rest of the named tail:
queue tray (Alt+Arrow move r49, sections still
owed per behaviors-r49 §4), quote persistence
and declined variants (verified real r46/r47,
behaviors-r49), prompt recall (r51), Stop +
Escape-stop (r50), scroll stick/follow (landed,
untouched here). First-response stall probe and
result-image viewer remain owed (§4).

## v1 record (7d6028d)

- Pill rests as the mode icon alone (clock
  Queue, pointer Steer) in a 28px circle beside
  Stop; hover, focus, open menu, held steer
  modifier, or in-flight send slides the word +
  chevron out to its left, icon pinned right.
- Whole pill opens the Queue/Steer menu
  (316px, top/end): "Queue follow-up / After
  the current work finishes" ↵, "Steer now /
  Guide the current turn now" ⌘↵, check on the
  picked row. The pick persists while the
  composer stays open; a new draft/thread
  starts from Queue.
- No steering support: nothing to pick — the
  clock icon alone queues the follow-up
  ("Queue follow-up · ↵", disabled with nothing
  to send).
- ↵ sends with the picked mode; ⌘↵ (Ctrl+Enter
  off macOS, AltGr-safe) steers one send while
  running, even with a completion menu open,
  without changing the pick (`effectiveSteer`).
  Idle, ⌘↵ is send-and-advance (#256): send,
  then move to the next visible thread (new
  draft after the last; new chat starts in the
  background) once the send settles accepted.

## Ported

- Pill rests icon-only (28px, transparent rest,
  wash when steering/menu-open/sending); word +
  chevron show while the menu is open or a send
  is in flight. Press toggles the menu and
  closes the other composer menus.
- `delivery_menu`: v1 rows, descriptions, ↵ /
  ⌘↵ caps, check on the picked row,
  `delivery-queue`/`delivery-steer` keys;
  `pick_delivery` sets the thread-scoped pick
  (Enter follows it, thread switch still resets
  to Queue) and closes the menu. Escape closes
  the menu as the nearer claim — it never stops
  the turn (`escape_stops_turn` gated too).
- No-steer agents: icon-only `queue` button
  queues the follow-up on press, gated by
  `can_send`, v1 label.
- ⌘↵/Ctrl+Enter in the composer editor
  (`send_chord`, Alt/Shift excluded): running
  steers this one send via a `steer_once`
  override in `composer_delivery`, pick
  unchanged, expected turn still named; a held
  secret is not claimed (never sent by habit).
  Queued-edit save and slash commands keep
  their existing submit path.

## Left (named, not hidden)

- Idle send-and-advance: the chord sends in
  place; moving to the next thread after
  settlement (and background start from a new
  chat) is not ported — no pending-send
  settlement seam client-side yet.
- Hover/focus/held-modifier pill expansion and
  the slide/spinner motion: rune exposes no
  hover/focus state for the pill here; expansion
  covers menu-open and sending only. Sending
  shows the word, not v1's spinner glyph.
- Menu anchor is the fixed seeded-composer
  position (permission-menu pattern), not
  pill-tracked on resize/dock-open.
- Seeded scenes unchanged by construction
  (seeded threads carry no daemon id, so the
  pill/menu never paint; keyboard only
  otherwise); no parity number claimed. Scroll
  paths untouched. Not release-ready: unsigned,
  no device test, scroll retest still pending.
- Gate: recorded in the lane report (fmt,
  clippy, targeted test, CI on push).
