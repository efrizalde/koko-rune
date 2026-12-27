# Transcript/composer r50 — Stop running turn

Lane `feat/transcript-r50`, base `origin/main`
`3e9c4c7` (r49 merge). Judge: koko `7d6028d`,
read as text via `gh api` (`Composer.tsx`
`ComposerSubmit`/`SendButton`, `composer/escapeStop.ts`
claim order via `onComposerEscape`,
`kit/controls.ts` destructive).

## Gap found

A running non-Pal turn had no prompt Stop: the
composer round button stayed the send arrow
(queue/steer submit), and the only interrupt
paths were the Pal dual-send Stop and the
transcript silence notice after a minute idle.
Escape did not stop either. v1: while running,
the round button is Stop (`testId="stop"`,
"Stop generation", destructive wash + stop
square, disabled as "Stopping…" while stopping),
queue/steer submits from Enter beside the
delivery pill, and plain Escape stops (#735)
once nearer claims (secret, queued edit,
completion, stash, selection, find, dialogs,
approval card) have passed; while stopping,
Escape is consumed with no second interrupt.

## Ported

- `stop_pal_turn` generalized to `stop_turn`
  (same `threads.interrupt`, `stopping` guard,
  named failure settle, never faked stopped).
- Composer send cluster: running (non-Pal or
  Pal with nothing typed) paints the v1 Stop
  button — key `stop` (`pal-stop` kept in Pal
  chat), label "Stop generation"/"Stopping…",
  destructive red wash (light 0.10 / dark 0.18,
  hover 0.15/0.25), red stop square dimmed
  while stopping. Pal typed follow-up keeps
  dual send + Stop. Enter queue/steer and the
  delivery pill are unchanged.
- Escape-stop: `escape_stops_turn` predicate
  (home page, no dialog/palette/settings/find/
  terminal focus/composer menu/secret catch/
  queued edit/approval card, turn running),
  hooked at the end of `rest::key` after the
  palette/find/rename/tag Escape claims, plain
  Escape only; consumed while stopping.
- Test `stop_button_and_escape_interrupt_running_turn`:
  predicate on/off (find + picker claims, idle),
  one `Interrupt` command naming the thread,
  no second interrupt while stopping.

## Left (named, not hidden)

- ↑/↓ prompt recall (`composer/promptDraft.ts`)
  still missing; ⌘↵ steer/send-and-advance
  chord still missing; delivery pill still
  flips mode on press instead of v1's menu +
  icon-only rest state.
- Stop spinner glyph while stopping is a dimmed
  square, not v1's spinner; no IconSwap motion.
- Seeded scenes unchanged by construction
  (seeded threads carry no daemon id, so
  `composer_running` is false and no Stop
  paints); no parity number claimed.
- Not release-ready: unsigned, no device test.
- Gate: `cargo fmt --check` clean; ohmyrust
  audit `--changed` exit 0 (pre-existing
  warnings only); CI 52081251943 linux green
  (fmt + clippy `-D warnings` + test incl. the
  new stop test), windows in progress at
  record time. Local targeted test compile
  killed after ~20 min under 12-lane load
  (load ~18), superseded by CI linux.
