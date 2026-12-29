# Round 60 dock parity: artifacts field + kit button fills

Lane `feat/r60-dock`, base origin/main `b0cec00`, pin
latest koko main `52d4680`. Judge: CI `52402485736`
linux `snaps` artifact (157 scenes, head `09c13d1`)
vs the 14 `parity/dock/reference-52d4680/` frames
(7 panes x light/dark), eye + pixel audit, dock
region x>=730. Whole-frame dock 95.3300 surface /
editor-dark 94.48 worst frame (r59 land report);
dock-only Δ8 editor-dark 96.28, files 99.24/99.40.

## Audit

- Editor-dark first: no non-AA defect. Gutter/editor/
  tab-bar/breadcrumb fills exact, tab underline exact
  (y89-90, #d8f795 both), syntax diff colours are AA
  fringe pairs only (no snap colour systematically
  maps to a different ref colour), flat-diff is 123px
  of header icon cores at Δ<=4 (collapse/plus ink,
  tuned r41). Residual is the glyph phase/weight
  text-AA floor, as recorded.
- One real paint cluster, all in Artifacts/previews,
  all under the Δ8 threshold (flat-region pairs):
  - Path input (y141-168, 13,198px dark): snap
    #1e1e1e vs ref #232323, Δ5. The input hand-rolled
    `wash(0.04)` in both themes; every other dock
    field (`search`) paints dark #232323 / light wash.
    Light already exact #e9e8e2.
  - Secondary pills on the artifact cards (Preview /
    Open in Claude, y282-305 + y396-419, 3,934px
    dark): snap #272726 vs ref #2c2c2b, Δ5 — wash
    0.05 over the #1b1b1a card; ref is alpha 0.075
    over that card (warm b-channel tracks the card,
    so a wash, not a solid). Light secondary already
    lands on ref #deddd7 at wash 0.05 (Δ1 rounding).
  - Disabled pills light (Preview file / Check
    publishing options, y177-200, 3,555px): snap
    #e6e5df vs ref #e8e8e2, Δ3. Disabled was wash
    0.036 dark-only, 0.05 light; 0.036 fits both
    (dark #1d1d1d already exact).
- No other flat mismatch >Δ1 anywhere in the dock:
  remaining pairs are Δ1 rounding (files/previews
  light bg, changes/history selected row) and the
  header icon cores above.
- Behavior basics: no broken basic found in the dock
  audit (tab press, editor multi-buffer/preview,
  scroll landed in prior rounds; no intent-only stub
  in the dock modules).

## Landed (src/dock.rs only)

- `field_fill(t)`: dark `hue(0x232323)`, light
  `wash(0.04)`; used by `search` (unchanged paint)
  and the artifacts path input (fixed).
- `button_fill(kind, t)`: Secondary dark wash 0.075 /
  light 0.05, Disabled wash 0.036 both themes,
  Primary/Ghost unchanged.
- Test `button_and_field_fills_match_the_52d4680_
  previews_refs` guards the measured fills.
- Gate: `cargo fmt --check` clean locally; targeted
  local test killed after ~15min under 12-lane load
  with no result — CI on push is the compile/clippy/
  test gate.

## Honest measure

All three defects are Δ<=5, inside the Δ8/255
tolerance, so the parity percentage does not move:
dock stays 95.3300 whole-frame / editor-dark 94.48
vs 52d4680 until a CI snap run re-measures, and even
then this fix claims no points — it removes ~20.7k
flat px/frame-set of wrong-token fill the metric
cannot see (13,198 + 3,934 + 3,555), landing each at
Δ<=1 of its ref. Eye-checked editor-dark and
previews-dark snap vs ref side by side; the previews
cards/input now read at v1 lightness by construction
(exact ref hex), pending the next CI snaps for a
rendered check.

## Owed still

- Secondary hover/press washes (0.08/0.10) now sit
  close over the dark 0.075 base; no seeded hover
  frame exists to measure v1's hover step — needs a
  hover capture before touching.
- Text-AA floor is the dock residual (editor code
  densest). Artifact preview webview, Notes
  page/gallery, dock resize (behaviors-left §5).

Not release-ready: unsigned, no device test.
