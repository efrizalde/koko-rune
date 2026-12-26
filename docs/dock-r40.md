# Round 40 dock parity (vs 6b5042c refs)

Lane `feat/dock-r40`, base main `885522e`.
Judge: `parity/dock/reference-6b5042c`. Δ8/255, seeded
CI snaps: base run 51932924890 (main `885522e`),
lane runs 51934919696 / 51935644023 / 51936145959
(linux green each: fmt + clippy `-D warnings` + test).
Dock region x726-1280 is the lane measure; whole
frame beside it (whole carries the sidebar, pals
lanes own it).

| Frame | Base whole/region | Lane whole/region |
| --- | --- | --- |
| changes light | 92.9035/97.9623 | 92.9137/97.9858 |
| changes dark | 90.0067/97.6664 | 90.0171/97.6906 |
| history light | 92.7461/97.5986 | 92.7563/97.6222 |
| history dark | 89.7519/97.0778 | 89.7624/97.1020 |
| files light | 93.5478/99.4510 | 93.5664/99.4939 |
| files dark | 90.6931/99.2524 | 90.7086/99.2881 |
| editor light | 92.7115/97.5187 | 92.7217/97.5423 |
| editor dark | 89.4591/96.4013 | 89.4696/96.4256 |
| pulls light | 92.9117/97.9891 | 92.9219/98.0127 |
| pulls dark | 90.0554/97.7776 | 90.0658/97.8018 |
| previews light | 93.2227/98.6742 | 93.2329/98.7233 |
| previews dark | 90.3246/98.4010 | 90.3351/98.4252 |
| notes light | 92.6509/97.3787 | 92.6611/97.4023 |
| notes dark | 89.7212/97.0069 | 89.7317/97.0311 |

Dock mean (14 frames): whole 91.4790 -> 91.4903,
region 97.8701 -> 97.8962. Worst frame stays
editor-dark, region 96.4013 -> 96.4256. No dock
frame regressed. Over the other filed 6b5042c
frames measured (44 of 48 mapped; composer/sidebar/
transcript light refs unmapped by name): terminal
+0.0073/+0.0099, sidebar/transcript/requests/find/
projects dark +0.0004, settings/onboarding/tasks/
machines/schedules identical; palette -0.0026 dark /
-0.0002 light (panel stroke in the palette row,
shared pack colour) and requests/find/projects
light -0.0005 (hand-off swap phase, 5px) are the
only regressions, kept for the dock gain.

Landed, each measured off the refs before editing:

- Panel glyphs (PANEL/PANEL_R/WINDOW, main + dock)
  stroke 1.8 -> 2, the Lucide default. At 1.8 the
  solid toggle cores painted 167/183/119 dark and
  79/141/198 light vs ref 179/203/126 and
  65/132/196 — coverage ~0.60 where the refs
  composite ~0.667; at stroke 2 cores land
  177/195/125 and 66/133/196. Panel ink steps down
  by the coverage ratio (`panel_chrome()` dim
  0.63/0.52, dock-collapse 0.64/0.50, terminal and
  empty-state glyphs likewise) so split/left-panel
  cores hold the ref 130 dark / 148 light.
- Swap glyph span: refs paint 12x8 ink (x1132-1143
  y19-26, 56px) where ours painted 10x8 (40px);
  artwork widened to chevrons M10 7 4 12l6 5 /
  M14 7l6 5-6 5 over a 4..20 shaft. Dark ink steps
  to dim 0.78 (core 134 vs ref 144); the same step
  in light measured negative (swap-box fails
  34 -> 60) and was dropped, light stays 0.58.
- Explorer expanded folders paint the open-flap
  glyph (FOLDER_OPEN, same artwork as the sidebar
  pack folder) instead of the closed folder: the
  6b5042c files refs show the inner flap line on
  src/payments. Files is the biggest frame gain.
- Dock-header plus ink dim 0.56/0.47: cores painted
  145 dark / 144 light vs ref 119 / 160, the same
  ink as the split glyph beside it; its centred
  stroke composites hotter.

Dropped as negative: list-tree tab-icon line
spacing 6/18 -> 5/19 (tab-icon box fails 95 -> 107
dark, 85 -> 97 light, reverted); swap light ink
step above. Editor ink scaling re-simulated optimal
at k=1.0 both themes (scale and gamma), shift
simulation optimal at (0,0) every dock frame, so
the editor residual stays text AA/LCD fringe.

Eye-checked editor-dark, notes-dark, files-dark
(incl. folder zoom) and titlebar glyph zooms
side-by-side vs the refs: layout, tabs, toggle,
swap span and open folders land on the reference.
ohmyrust audit: 1 pre-existing error on main
(pals_create waiver reason), none from this lane.
Not release-ready: unsigned, no device test.
