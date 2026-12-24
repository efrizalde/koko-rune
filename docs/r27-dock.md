# Round 27 dock thumb shadow / Sort fill (vs 04b022b refs)

Lane `feat/dock-r27`, base origin/main `8c84d1a`.
Latest koko main re-verified `04b022b` (v0.4.5) at
lane start and end; no chase owed. Seeded snaps Δ8
whole-frame 1280x820, light/dark, against
`parity/dock/reference-04b022b`. Base is CI
51664185199 linux `snaps` (branch pushed at base);
lane is CI 51665527821 linux `snaps` (local build
starved under parallel-lane load, load avg 11, so
measurement ran through CI; untouched surfaces
came back byte-identical scores).

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 94.9383/94.1399 | 94.9383/94.1399 |
| dock-history | 94.9714/94.4744 | 94.9714/94.4744 |
| dock-pulls | 95.1074/94.7648 | 95.1172/94.7634 |
| dock-changes | 95.1280/94.7309 | 95.1280/94.7309 |
| dock-previews | 95.4494/95.0195 | 95.4494/95.0195 |
| dock-notes | 95.6325/95.2474 | 95.6325/95.2474 |
| dock-files | 95.7587/95.4094 | 95.7587/95.4094 |

Dock mean (14 frames) 95.0551 -> 95.0557;
bad px 726617 -> 726528. Pulls-dark -0.0014
(~15px shadow edge) is the only frame below base.

Eye first: dock already v1-like side by side on
editor/changes/pulls/previews; residual is text
AA/LCD fringe plus shared sidebar/transcript/
composer columns in frame. The largest fixable
real delta was ink, not layout:

- **Neutral segmented thumb had no shadow.** Ref
  ring above/below the white thumb is #e1e1db /
  #dbdad5 light, #212121 / #1e1e1e dark in the
  track padding (04b022b pulls kind + state);
  ours painted flat track fill. Accent thumbs
  paint no ring (changes source, history scope),
  so the shadow is neutral-active only, called
  conditionally (a zero-offset shadow still
  paints its blur — first attempt ringed every
  segment and dropped history/changes light).
  shadow(1, 2, black 0.08): pulls-light +0.0098,
  ring within Δ4 of ref rows.
- **Sort pill dark fill.** Ref #262626, wash 0.05
  painted #212121. Explicit hue dark, light wash
  unchanged (already exact). Δ5, inside Δ8, so
  visually correct but metric-neutral.

Gate: CI 51665527821 linux success (fmt --check,
clippy `--all-targets -D warnings`, workspace
tests, no-JS/Python gate, snap capture); windows
job still in progress at lane end. Eye-checked
CI pulls-light snap vs the 04b022b ref: v1-like,
thumb shadow subtle like ref, no clipping. Not
release-ready: unsigned, Grope device test zero.
