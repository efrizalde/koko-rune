# Onboarding + palette r95 (vs koko `2f5f43a` v0.5.9)

Base `9818a8a`, branch `feat/r95-onboarding-palette-parity`.
Judge: `docs/parity-2f5f43a.md` (build `1f17aa2` vs
`reference-2f5f43a`) and v1 source at `2f5f43a` via
`gh api`.

## Onboarding (96.48 light / 95.79 dark)

- The drop from the `4dcaca7` refs (96.96 / 96.23) was
  one copy swap: v1 `onboarding/Hero.tsx` SUBLINE now
  reads "Claude Code, Codex, OpenCode, Grok Build,
  Antigravity, and ACP agents in one workbench."; the
  snap still said Cursor. Ported verbatim
  (`src/onboarding_hero.rs` SUBLINE + guard test).
  The other onboarding files that moved between pins
  (AgentsScene / ConnectScene / PermissionList) only
  changed toast ids and copy-success gating, no paint.
- Expected recovery is the copy delta itself
  (ref-vs-ref onboarding scores 99.47 light); residual
  stays glyph AA over the Gargantua backdrop. Not
  re-measured in this lane.

## Palette (95.99 light / 95.89 dark)

- `Palette.tsx` is byte-identical between `4dcaca7`
  and `2f5f43a`; `paletteSearch.ts` only re-tiered
  query ranking. The light drop (96.17 -> 95.99) is
  capture state: the light `reference-2f5f43a` frame
  paints "Switch to recent thread" (Ctrl+O) after Go
  back, pushing Copy link below the fold, while the
  dark frame's switcher MRU held only the open thread
  and paints no such row. koko-rune listed the row
  never (owed since r68), so its seeded snap matches
  the dark frame's row set and misses the light one.
- Landed the row properly: MRU tracking
  (`Rest::recent_threads`, v1 `recentThreads.ts`
  move-to-front / dedupe / cap 20, recorded on thread
  open and history moves), switcher entries (open
  thread first, archived/closed dropped, cap 10),
  the Suggested row on home when the list holds
  another thread (v1 order after Go back, `rewind`
  glyph, v1 keywords), bounce on run, and the
  `recent-thread-switcher` keybinding (mod+o,
  Settings > Keyboard row, press bounces; a focused
  terminal yields the chord, v1 `keys.ts`).
- Seeded palette scene unchanged: seed rows carry
  empty ids and record no MRU, so the snap still
  paints the dark frame's ten rows. The light frame
  mismatch is the capture's MRU, not paint; seeding
  an MRU would trade the light gain for a dark loss.

## Still owed (honest)

- Hold-to-preview switcher overlay (v1
  `threadSwitcher.ts` session: hold modifier, walk
  with repeated presses, release to open, Escape
  cancels). A press here switches at once, as a tap
  does; there is no preview list yet.
- Space tile initials arm only; project
  folders/repositories rows; notes/pulls page gating;
  Themes Live background row; WorkingGlyph breathing;
  thread-row machine names (carried from r93).
- Onboarding toast-id / copy-success gating deltas
  above, if toast identity is ever modelled.

## Verification

Targeted tests in the lane return; full gates left
to CI per lane rules (1.5 shared CPUs, 12 lanes).
