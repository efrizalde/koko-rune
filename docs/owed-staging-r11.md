# Round11 owed: terminal explain/fix staging, context menu, SGR-pixels, sync hold

Lane `feat/owed-staging-r11`, 2026-12-24. v1 pin
re-verified at lane start: koko main still
`49fe014` (0.4.3, `gh api`), so no refs/kokod
bump owed. Behaviour ported from v1 source at
that pin (`terminal/Terminal.tsx` `ask`/`stageAsk`
+ menu, `composer/quotes.ts` + `QuoteChips.tsx`,
`composer/secretCatcher.ts`, `platform/keys.ts`
`SHORTCUT`, `nav/overlay.tsx` ContextMenu/MenuItem,
`terminal/keys.ts` `terminalMouse`, `terminal/vt.ts`
1006/1016).

## Explain / fix staging

- ⇧⌘I / ⇧⌘X (Ctrl+Shift+I/X off macOS) stage the
  selection as a citation chip in this thread's
  draft with the v1 ask preset as its comment
  (`src/quote.rs`, v1 `makeTerminalQuote`): trim,
  4000-char cap counted in UTF-16 units like v1's
  JS strings (a straddling character left out
  whole, omitted count kept), blank selection
  makes no chip, no thread does nothing.
- Staging first asks `terminals.history.list`
  (thread scope, failures unfiltered, limit 100 —
  v1 `stageAsk`) on its own outbox leg
  (`Out::AskHistory`), so the answer never paints
  the history panel; the latest entry for this
  terminal (`terminal_id`, now parsed) rides as
  context — masked display command, exit code,
  cwd override. A failed/absent history stages
  without it (v1 catch). Seeded panes stage at
  once without context.
- Chip paint is v1 QuoteChips: quote glyph,
  first-line preview (64 clip), `Terminal · exit N`
  source label (+ `· truncated`), face expands to
  cwd · command · exit · omitted + the full
  selection (160px scroll), comment under the row,
  pencil opens the comment editor (Save ↵ / Send
  ⌘↵, Escape closes like Save), remove ×. Chips
  belong to their thread's draft: only the open
  thread's paint, count toward send, and serialize
  ahead of the user's words on send (v1
  `quoteParts` + `serializeQuote` terminal leg,
  blockquoted with context lines); they clear only
  on send success, like attachments. One draft
  holds 8 (v1 `MAX_QUOTES`); past that the notice
  says why instead of v1's silent drop + success
  toast — named deviation.
- Secret hold (v1 `findSecret` + hold bar): a
  selection matching the prefix rules (Anthropic/
  OpenAI/GitHub/AWS/Slack/GitLab/Stripe/Google,
  word-boundary, test keys excluded), a PEM block,
  a 100+ char JWT, credentialed URL (documentation
  placeholder passwords excluded — the exact v1
  list is approximated with the common spellings
  and template shapes), or a key-like assignment
  with a random-looking value (entropy, SHA/UUID/
  path exclusions) is held, not staged: the bar
  names what it looks like ("a GitHub key", "a
  private key", …) with Cancel / Add to draft
  anyway. Earliest-then-longest wins across
  readings, as v1.
- Not ported: message/file/side quote chips (only
  the terminal source exists), quote persistence
  across restarts, waiting quotes for a composer
  that is not showing (the chip holds by thread
  id and paints when that thread opens).

## Context menu

- Right-click on the screen (rows or empty area)
  opens v1's menu at the pointer when no tracking
  program owns the button, or with shift held
  (v1 `onAuxClick`): Find, Command history, Copy,
  Explain this, Fix this command, Paste, Scroll
  to latest — 192 wide, 26px rows, v1 shortcut
  labels (explain/fix spell ⌘⇧I/X on every
  platform, v1's own `SHORTCUT` quirk), explain/
  fix disabled without thread or selection, paste
  disabled once exited. Scrim press dismisses;
  keyboard navigation of the menu is not ported.
- Paste from… is absent: v1 shows it only when
  machine clipboard sources exist, and there is
  no machines-clipboard model yet. Owed with that.

## SGR-pixels + synchronized-output hold

- DECSET 1016 reports text-area pixel coordinates
  instead of cells (drag/hover/wheel all carry the
  pixel point); mode interplay matches v1 vt.ts
  (1006 on drops pixels, 1016 on takes SGR, 1016
  off leaves SGR), DECRQM answers 1006/1016.
  Deviation: v1 passes the window point as px/py;
  ours is screen-relative, as DECSET 1016 spells.
- Synchronized output (2026) holds the painted
  frame from before the hold while the grid keeps
  folding (v1 `changed`); the chunk that ends the
  hold paints whole, and a 1s guard releases a
  stuck hold (mode cleared, v1 `syncGuard`),
  ticked from `Rest::tick`.

## Verification

Unit tests mirror v1: terminal quote serialize/
cap/omitted/blank (quotes.test.ts), secret prefix
rules + PEM/JWT/URL/assignment + non-secrets
(secretCatcher.test.ts cases), explain chord →
history leg → chip with context + notice, secret
hold, menu open/closed, SGR-pixel bytes + mode
interplay, sync hold/release/guard. Seeded scenes
unchanged by construction (no selection, menu,
hold or chips painted), no Δ8 claimed. Not
release-ready: unsigned build, no device test.
