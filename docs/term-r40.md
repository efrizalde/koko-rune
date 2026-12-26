# Terminal parity r40 (sidebar-in-frame + pane header vs 6b5042c)

Base `885522e` (origin/main, round39 merge + export
fix). Ref pin `6b5042c`
(`parity/r5/reference-6b5042c/`), Δ8/255, whole-frame
1280x820. Baseline snaps: r39 CI 51918415357 linux
`snaps` at `04f751a` (the seeded-Pals fix already on
main; centre/pane unchanged since).

## Audit first

The r39 numbers are the starting point, not 93.13:
terminal light 95.46 / dark 95.15 whole-frame,
sidebar 93.31/92.73, centre 93.49/93.22 (transcript
lane), pane 98.21/98.04. Eye-check at 2x: pane text
geometry exact, residual AA. The real, fixable diffs
in the sidebar-in-terminal-frame and pane header:

- **Pals labels painted ~1.7x too strong.** v1
  `muted(t, f)` is ink 0.598 light / 0.58 dark
  *scaled by f* (`composer/Menu.tsx`); the port
  copied the fraction as the alpha (`dim(0.58)`).
  Measured cores: "Pals" 105/159 vs ref 155/105,
  "No Pals yet" 126/137 vs ref 169/92. Same bug in
  the Show-more, Groups header/empty, and
  `PalsEmptyLine` labels (all `muted(t, 0.48-0.58)`
  in v1 `PalsSection.tsx`/`GroupsSection.tsx`/
  `ComputerPals.tsx`).
- **Pals +/… glyphs too dark.** v1 kit IconButton
  rest glyph is `iconSecondary`, core 106/153 on
  the refs; ours `dim(0.72)` painted 73/189.
  `muted(1.0)` lands on the ref core.
- **"Pending" badge too big.** v1 badge Label is
  size 10/500 (`sidebar/rows.tsx`); ours 12/500
  painted 44px wide vs ref 36, cap top 2px high.
  Hourglass ink already identical (x277-285).
- **Pane header +/panel too faint.** Calibrated to
  the 04b022b cores (#a0a09c); at 6b5042c the ref
  cores are 128/118 light, 138/143 dark vs ours
  159/138, 118/141. Both now `dim(0.52)`.

Not touched, named: centre transcript (parallel
lane), sidebar pack-glyph ink `dim(0.72)` generally
(35 call sites across composer/dock/settings —
same too-dark direction on the 6b5042c refs, but a
global token change is its own lane, not smuggled
into terminal), truncation-width/font-metric diffs,
rail glyph shapes, text AA.

## Change

- `Tokens::muted(f)` in `src/main.rs` + unit test;
  Pals section labels and `icon_btn` use it.
- Pending badge 12 -> 10px.
- Terminal pane header +/panel `dim(0.52)` both
  themes, comment re-measured at 6b5042c.

## Measured

After-snaps: CI 51933601195 linux `snaps` at
`b18036d`, eye-checked light sidebar + pane against
the refs (Pals/No Pals yet/Pending now at ref
weight; pane header glyphs at ref darkness).

| frame | whole before -> after | sidebar | centre | pane |
| --- | --- | --- | --- | --- |
| terminal light | 95.46 -> 95.48 (+0.02) | 93.31 -> 93.35 | 93.49 -> 93.49 | 98.21 -> 98.23 |
| terminal dark | 95.15 -> 95.18 (+0.03) | 92.73 -> 92.79 | 93.22 -> 93.22 | 98.04 -> 98.07 |

Small because the fixed ink is a few hundred
pixels; it is the real residual in this frame
beside centre-transcript and text AA, not a
geometry shift. No negatives: every other
ref-backed frame sharing the sidebar is flat or
up vs the same baseline snaps (projects
+0.03/+0.04, palette +0.02/+0.02, requests
+0.02/+0.03, tasks/schedules/machines/settings
+0.00/+0.01; find's jump is the r39 find lane
already on main, not this slice).

Gate: CI 51933601195 linux fmt + clippy
`-D warnings` + test green (windows still in
progress at docs time). Not release-ready:
unsigned, no device test.
