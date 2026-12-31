# Palette r69 (vs koko `4dcaca7` v0.5.8)

Base `origin/main` `17815aa`, branch `feat/r69-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`), owed items in `docs/palette-r68.md`.

## Landed

- **Close pane row.** v1 lists `close-pane` in Suggested
  after Split right, gated on `inSplit && page === 'home'
  && !settingsOpen`, keywords `close pane split group
  column`, caps from the `close-pane` chord
  (`mod+shift+w`, already the local default). koko-rune
  had `close_pane` (chord, Reopen-tab memory) but no
  palette row. Row now paints only with two panes on
  home outside Settings, so the seeded palette scene is
  unchanged; running it closes the split through the
  existing `close_pane` (palette closes first, as v1's
  run-after-close), remembering the pane for Reopen tab.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread, space switch/rename inside
  Suggested (ours paint as a separate Spaces group below
  Projects), project rename/add/add-group/clone/folders/
  repositories. Go back also paints unconditionally
  here; v1 gates it on back history (or Settings open)
  — gating it needs the seeded scene to carry a back
  entry, a `src/main.rs` seed change outside this lane.
- Toggle right sidebar / Split right / Mark unread /
  Next attention / Copy surface page gating (v1 hides
  them off home/notes/tasks as applicable) not ported.
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork.

## Verification

`cargo fmt`; assertions added to
`palette_suggested_matches_v1_order_and_actions`
(no row single-pane, row after Split right with caps
in a split, run closes split + remembers pane).
No snap re-capture: seeded scene unchanged by
construction (single pane). Full test/clippy left to
CI per lane rules.
