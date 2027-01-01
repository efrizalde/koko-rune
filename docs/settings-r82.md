# Settings r82 — Landed-row anchor + reveal retries

Lane `feat/r82-settings`, base `2c0b3ae`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r81.md`: the MCP section
(needs the daemon-lane `providers.list` catalog
decode), landed-row anchor, cycle-on-press
selects, and the back row's `autoFocus`. This
lane closes the landed-row anchor — also the
framing drag behind r81's v052 settings-storage
(91.35/77.81) and usage-profile (~72.5) frames.

## Comparison (v1 judge)

- v1 `settings/anchor.ts` at `4dcaca7`: opening
  Settings at a section holds the section id
  until it mounts; the header then scrolls to the
  top (`revealHeader` retries each frame, at most
  30 tries, because a just-mounted list drops the
  first request), keyboard focus moves to the
  heading after 80ms, and the card tints
  (`optionSelected`, 700ms hold + 0.4s fade)
  unless Reduce Motion is on. A plain tab pick
  forgets the aim (`aimAt(null)`); a control
  result aims at its row, falling back to the
  section if the row never mounts.
- The port's `enter_settings_tab`/`open_section`
  switched tab/sub-page only: no scroll, no
  focus, no tint. The seeded storage scene
  painted the tab top while the v1 ref lands via
  search on Worktrees; the seeded usage-profile
  reveal was one-shot, so a dropped first request
  left the snap at the page top.

## Ported

- Landing state on `Settings` + `aim_landing` /
  `clear_landing` / `tick_landing` in
  `src/settings.rs`: aim on search-result and
  deep-link entry, forget on plain tab pick,
  scroll retry per poll (30, v1's cap), focus
  after ~5 polls, tint lit until hold+fade end
  (skipped under Reduce Motion), expiry driven
  by the poll clock. Section headers carry the
  scroll/focus key and are focusable; the lit
  card paints the selected-rail fill (the port's
  `optionSelected` token) via `Tokens.landing_lit`.
- Control results land on their holding section:
  control rows carry no search-id keys in the
  port yet, so this is v1's own fallback, named
  here rather than hidden.
- Seeded storage scene aims at Worktrees with
  tint off (the ref shot 2s after landing, tint
  gone); seeded usage-profile reveal retries 30
  polls instead of one-shot. Both are the r81
  framing drags; re-measure owed at land time.

## Left (named, not hidden)

- Control-row landing (needs search-id keys on
  rows), the MCP section, cycle-on-press selects
  (schedule editor, pairing expiry), and the back
  row's `autoFocus` — as r81 left them.
- Tint paints solid for hold+fade; v1 fades
  0.2s in / 0.4s out. No fade seam used here.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on touched files; CI is the full
  gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
