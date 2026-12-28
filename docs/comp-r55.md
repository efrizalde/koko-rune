# Composer/transcript r55 — queued actions hide at rest, labelled Steer pill

Lane `feat/composer-r55`, base `origin/main`
`e59b61c` (r54 merged). Judge: koko `a29d4c6`,
re-verified latest main at lane start (`gh api`
main = `a29d4c6`). Audit of the named candidates:
quote persistence landed (`src/quote.rs` staged
chips persist per thread), declined-question
variants landed (r40/r42/r46–r49,
`DeclinedReturn`), local clock landed r52
(Rune `LocalTime`; named `time_zone` conversion
still owed, no tz db), stall label landed
(`transcript.rs` "No response from …"), image
viewer landed r53 (markup + attach-region
`eb1a656` still owed). Biggest current
divergence: the queued tray still painted the
pre-`0bd4050` shape — Steer icon showing at rest
on every steerable row, lone row pinned with all
actions at rest — which v1 reversed in the
`7d6028d..a29d4c6` delta. This lane ports that
reversal. Scroll paths untouched.

## v1 record (a29d4c6, `0bd4050`)

- Queued row actions stay hidden at rest across
  single, attached and multi-row queues, matching
  Background tasks and Subagents; resting rows
  show metadata only. No `pinActions`, no
  collapsing slots, no double-hover Steer
  expansion.
- On hover or keyboard focus, edit/move/merge/
  pause/remove reveal as icon buttons beside a
  labelled Steer pill on the right edge
  (secondary fill, "Steer" 12/500 + 13px glyph,
  marginLeft 2, padding 8/6) while the running
  turn can take a steer. Focus order: pause,
  remove, then Steer.
- A paused row, or a turn that cannot steer,
  omits Steer and keeps the same hover reveal.
- The row's right column (minWidth 52, padding
  4/2) trades its trailing value (image count)
  for the actions on reveal; hidden actions stay
  mounted for Tab.

## Ported

- `queued_row`: reveal is hover/focus only (lone
  row no longer pinned); slot wrappers deleted;
  actions gap 2, icon buttons at kit sm geometry
  (24px, radius 8); remove now precedes Steer.
- Steer is the labelled secondary pill: fill ink
  0.05 light / 0.075 dark, hover 0.08 / 0.105
  (kit `controls.ts` secondary), radius 8,
  padding 8/6, marginLeft 2, "Steer" 12/500
  beside the 13px glyph at 0.7. Same
  `QueueSteer` call and optimistic row removal;
  focus on the pill reveals the row like any
  other action.
- Right column: min width 52, padding 4/2,
  trailing image count (`+N`, only when not
  images-only, as v1) sizes it at rest and
  trades for the actions on reveal; hidden
  actions stay mounted out of layout (zero-width
  absolute, opacity 0) so Tab reaches them and
  the preview reclaims the width at rest.
  Paused/blocked/Pal-note meta stays beside the
  title in both states, as v1.
- Seeded `queued-tray{,-dark}` scene changes by
  design: at rest no Steer icons paint (refs at
  the `7d6028d` pin still show them; recapture
  against `a29d4c6` owed by the measure lane).
  No parity number claimed.

## Left (named, not hidden)

- Image viewer markup + attach-region
  `eb1a656`, Copy/Download/Open-in-tab, gallery,
  morph/zoom (r53 list stands).
- First-response stall probe (client liveness),
  named `time_zone` conversion, attachment
  budget `3999da0`, remote new-chat mid-create
  queue `a5dfc3c`, Pal single Stop/Send
  `37e6670`, `@`/`#` completion lists (r54 list
  stands).
- Queued-row tails: merge-confirm dialog when an
  attachment would change paragraph, image
  thumbnail/paperclip trailing (still `+N` text),
  reveal motion, Steer tip/shortcut caps.
- Not release-ready: unsigned, no device test,
  scroll retest still pending.
- Gate: `cargo fmt` clean; targeted
  `queued_actions_hide_at_rest` Runtime test
  (at-rest layout reclaim, hover order with
  Steer on the right edge, paused omits Steer,
  pill click steers, lone row focus-only reveal)
  — result in the lane report; CI on push is the
  gate of record (clippy + full tests).
