# Terminal/find r38 (owed keys: find-back, blink/cursor, agent menu)

Base `28ce2f9` (origin/main, round37 merge). v1 judge
read at latest main `6b5042c`
(`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`, v0.5.0):
`terminal/{Terminal.tsx,keys.ts,vt.ts}`,
`find/{FindBar.tsx,keys.ts}`, `tabs/Strip.tsx`,
`dock/{Dock,documents}.tsx`,
`packages/koko-client/src/unifiedProviders.ts`.

## Audit first (what was actually owed)

- Find-back: thread find ⇧Enter + ⇧⌘G + previous
  button already landed (r32/r36). Terminal scrollback
  find has no ⇧Enter in v1 — Enter steps forward,
  the ↑ button steps back (`Terminal.tsx` search bar
  `onSubmit={() => find(search)}`) — so none was
  added; adding it would diverge. The real gap was
  the guard: root ⌘G/⇧⌘G stepped the thread find
  even with the terminal focused or another page up,
  where v1 `findPane()` returns null and the key
  belongs to that surface.
- Blink/cursor: cursor painted steady, always the
  DECSCUSR shape, from first output, block hiding
  its glyph, OSC 12 colour ignored. v1: 600 ms
  blink while focused (`BLINK_MS`), typing restarts
  solid, unfocused is the inactive outline and never
  blinks, nothing before `cursorInitialized` (first
  focus or alternate-screen switch), block paints
  its glyph in the surface colour, `cursorOverride`
  wins. SGR blink/overline pens are tracked in v1's
  vt and painted by neither — still unpainted here,
  now by parity rather than omission.
- Agent menu: the live v1 surface at 6b5042c is the
  tab-strip + menu (`tabs/Strip.tsx` AddMenu: New
  terminal, separator + "Agent CLIs" + provider
  rows); `TerminalPane`'s own cli menu is not mounted
  by the app (fixture only), and the dock + menu has
  no agent rows. This app has no tab groups, so the
  menu rides the terminal pane header + (which
  previously created a shell directly — v1's + opens
  a menu in both places).

## Became real

- ⌘G/⇧⌘G yield when the terminal is focused, a
  non-home page is up, or Settings is open (v1
  `findPane`); Escape closes the terminal menus.
- Cursor blink: DECSCUSR odd/even blink (its
  intermediate-space parse was dead — `CSI Ps SP q`
  never matched, so shape never changed either),
  DECSET 12
  pane option (default on, DECRQM 12 answers it),
  600 ms toggle only while focused + window visible
  (hidden window skips, v1 interval check), typing
  and focus restart solid, blur paints the outline
  steady, tab switch remounts uninitialized, exit
  hides. Polling rides `needs_tick` (offline too);
  the embedded login terminal blinks the same way.
- Block cursor glyph in surface colour, outline
  shape, OSC 12 / theme cursor colour.
- Agent-CLI menu: New terminal + Agent CLIs from
  the live `providers.list` catalog
  (`selectableProviders` Cursor/Grok rule, available
  + binary_path only), provider marks, 216 wide.
  Picking one queues `terminals.create` with
  `command: [binary_path]`; the settle stamps the
  session kind (FIFO per create in flight, failed
  creates consume theirs), tab reads
  `{display} {n}` among its kind with the provider
  mark (v1 TerminalPane label).

## Measured (Δ8/255, whole-frame 1280x820)

Ref pin `6b5042c` (`parity/r5/reference-6b5042c/`).
Baseline snaps: main `28ce2f9` CI 51897643138 linux
`snaps` artifact. Seeded scenes are untouched by
this slice (menu closed, seeded cursor none, key
guard only), so after-snaps must match baseline
exactly; verified below (CI 51907170005 linux
`snaps` at `0de525e`, eye-checked terminal + find
light against the refs). Delta 0.00 on every frame.

| frame | baseline vs 6b5042c | after |
| --- | --- | --- |
| terminal light | 93.13 | 93.13 |
| terminal dark | 90.32 | 90.32 |
| find light | 93.30 | 93.30 |
| find dark | 90.48 | 90.48 |
| terminal pane 735,46-1272,812 light | 98.12 | 98.12 |
| terminal pane dark | 97.95 | 97.95 |
| find panel 816,54-1256,220 light | 96.13 | 96.13 |
| find panel dark | 95.67 | 95.67 |

Whole-frame residual is the seeded sidebar (no Pals
section in the seeded scene; ref has it) + text AA,
as measured in docs/parity-termfind-r36.md. No
parity gain is claimed from this slice; the claim
is behavior, with no regression.

Gate: CI linux fmt + clippy `-D warnings` +
test green (438 + 12 xtask tests; first runs
caught a closure
borrow and the dead DECSCUSR parse, both fixed).
ohmyrust audit errors 0 before and after.

## Left (named, not hidden)

- Reduced-motion: no signal in this app, so blink
  ignores it (v1 `REDUCED_MOTION` gate owed).
- Menu anchor is seeded-window geometry (1280 wide)
  like the context menu clamp; a resized window
  does not re-anchor it under the +.
- Agent menu has no "New terminal on…" machine
  submenu and no Browser/Changes/PR/Review/Recap
  rows (tab-group surfaces this app does not have).
- Find: placement third-down, reading-row first
  jump, older-history paging, closing-find position
  restore, local dates (r36 list, unchanged).
- Terminal: context-menu keyboard nav, Ctrl+2 /
  Ctrl+Shift+- (no Rune keyChar).
- Not release-ready: unsigned, no device test.
