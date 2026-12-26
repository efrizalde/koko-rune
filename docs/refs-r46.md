# r46 measure/refs audit vs koko `7d6028d` — 2026-12-27

Independent reproduction of the r45 merged Δ8 measure,
refs completeness check, worst-frame ranking, and
residual-cause audit for the next lanes. Docs only, no
code changes. Base origin/main `09a1116`.

Koko main re-verified at audit start and end: still
`7d6028db3a54f758dffb2b936c56197fc121367b` (v0.5.1) =
pin = refs = bundled kokod. No stale-pin label owed, no
chase owed.

## Refs completeness: 48/48, manifest pin correct

All six `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-7d6028d/`
dirs checked against their `manifest.json`:

- sidebar 2, transcript 2, composer 4, dock 14, r4 12,
  r5 14 = **48/48 frames present**, 24 light + 24 dark.
- Every manifest carries
  `v1_rev 7d6028db3a54f758dffb2b936c56197fc121367b`.
- Every manifest file entry matches a PNG on disk, and
  every PNG is exactly 1280x820 with byte size equal to
  its manifest `bytes` value. No missing, extra, partial
  or wrong-size frames.

## Exact Δ8 reproduction

Seeded snaps from the latest green linux CI at/after
`45cafa5`: CI 52024287422 `snaps` artifact (linux job
success: fmt + clippy `-D warnings` + test + snaps 107;
windows job still running at audit time, irrelevant to
the measure). Each of the 48 frames scored with the
repo's own `xtask compare` (Δ8/255 per channel,
whole-frame 1280x820, per-frame 2dp) against
`reference-7d6028d/`. Frame mapping: sidebar
selected→`sidebar-selected`, transcript
rich-bottom→`transcript`, composer draft→
`composer-draft`, model-picker→`picker-open`, dock tabs
→`dock-<tab>`, r4/r5 same-name; light = unsuffixed snap,
dark = `-dark` snap.

- **18-surface mean 96.3308% — 3.6692 behind**
- **per-image mean 96.0244% — 3.9756 behind**
- Reproduces `docs/report-r45-merged.md` exactly, every
  surface and every frame at 2dp. No drift, nothing
  projected or rounded up.

Surface ranking (worst first; light/dark):

| Surface | Score | Light | Dark |
| --- | ---: | ---: | ---: |
| dock (14 frames) | 95.1050 | — | — |
| terminal | 95.3300 | 95.48 | 95.18 |
| find | 95.5000 | 95.65 | 95.35 |
| projects | 95.6200 | 95.76 | 95.48 |
| transcript | 95.6750 | 95.81 | 95.54 |
| settings-general | 95.8300 | 95.96 | 95.70 |
| onboarding | 96.0100 | 96.50 | 95.52 |
| settings-appearance | 96.1400 | 96.21 | 96.07 |
| picker | 96.2200 | 96.33 | 96.11 |
| palette | 96.3200 | 96.46 | 96.18 |
| requests | 96.5400 | 96.66 | 96.42 |
| machines | 96.6100 | 96.73 | 96.49 |
| schedules | 96.6650 | 96.83 | 96.50 |
| settings-agents | 96.8150 | 97.01 | 96.62 |
| tasks | 96.9650 | 97.07 | 96.86 |
| settings-accounts | 96.9800 | 97.07 | 96.89 |
| sidebar | 97.6850 | 97.77 | 97.60 |
| composer | 97.9450 | 98.02 | 97.87 |

Dock tabs (light/dark): changes 95.30/94.92, history
95.10/94.61, files 95.90/95.54, editor 95.05/94.31,
pulls 95.25/94.90, previews 95.57/95.17, notes
95.13/94.72.

Worst frames overall: dock-editor-dark 94.31,
dock-history-dark 94.61, dock-notes-dark 94.72,
dock-pulls-dark 94.90, dock-changes-dark 94.92,
dock-editor-light 95.05, dock-history-light 95.10,
dock-notes-light 95.13, dock-previews-dark 95.17,
terminal-dark 95.18. The ten worst frames are nine dock
frames plus terminal-dark. Dark is worse than light on
**all 24** light/dark pairs (mean gap 0.336, range
0.14–0.98; onboarding widest).

## Residual causes (eye + diff regions)

Method: Δ8 bad-pixel masks (max channel delta > 8) for
dock-editor-dark/light, terminal-dark, find-dark,
projects-dark, transcript-dark, composer-light;
heatmaps and 2x ref/new crops eye-checked; bad-pixel
mass split by pane (rail x0-48, sidebar x48-340, center
x340-760, right x760-1280); ±2px shift test; delta
histograms. Scratch analysis only, nothing shipped.

Headline: **the residual is text rasterization, not
layout.** In every audited frame ~97% of bad pixels sit
within 1px of a reference edge (glyph/icon outlines);
backgrounds, pane geometry, chip colours and row
positions match (sampled inline-code chip background
identical `(27,27,26)` both sides). The ±2px shift test
scores best at (0,0) everywhere — no global offset to
chase. Crops show identical text placement with
slightly different glyph weight/AA. Chasing 1px layout
steps will not move these numbers; the rasterizer will.

Bad-pixel mass by pane (dark frames):

| Frame | Bad px | Sidebar | Center | Right |
| --- | ---: | ---: | ---: | ---: |
| dock-editor-dark | 59,758 | 17,426 (29%) | 24,651 (41%) | 16,004 (27%) |
| terminal-dark | 50,549 | 16,567 (33%) | 23,843 (47%) | 8,416 (17%) |
| find-dark | 48,843 | 16,567 (34%) | 18,723 (38%) | 11,830 (24%) |
| projects-dark | 47,483 | 16,994 (36%) | 18,896 (40%) | 9,891 (21%) |
| transcript-dark | 46,858 | 16,567 (35%) | 18,723 (40%) | 9,891 (21%) |
| composer-light | 20,816 | 15,261 (73%) | 1,679 (8%) | 2,213 (11%) |

Per worst surface:

- **Shared chrome (all surfaces, biggest lever).** The
  sidebar alone contributes ~16.6k bad px to every dark
  frame — 35% of transcript-dark, and 73% of even the
  best frame (composer-light). Sidebar + transcript
  centre is ~72–80% of find/projects/transcript bad
  mass. Any glyph AA/weight/hinting improvement in the
  shared text stack moves all 48 frames at once; no
  per-surface fix outranks it. Dark frames suffering
  more on every pair points at gamma/weight on dark
  backgrounds specifically.
- **Dock (95.1050, worst).** On top of shared chrome,
  the right pane adds dense small text: editor-dark
  right pane 16,004 bad px (27%), mono code glyphs
  throughout; history/notes/pulls/changes dark all
  94.61–94.92. Editor is worst because code fills the
  pane edge to edge. Lever: mono font metrics/weight
  and small-text AA in the dock, after the shared stack.
- **Terminal (95.3300).** The terminal pane itself is
  only 8,416 bad px (17%) — sparse mono lines, densest
  rows y116–182. The surface ranks second-worst mostly
  because shared sidebar+transcript chrome dominates
  its frame, not because the terminal pane is broken.
  Fix shared chrome first; terminal mono second.
- **Find (95.5000) / projects (95.6200).** Overlays
  (find bar + results right pane 11,830 bad px;
  projects menu) are present and correctly placed;
  residual is again glyph AA in overlay + shared
  transcript. Long transcript lines are the densest
  rows in the frame (y325–332, 500–637 bad px/row).
- **Transcript (95.6750).** Body text AA across the
  wide column; no wrapping, chip or spacing defect
  found by eye or sampling.

Near-threshold mass: in dock-editor-dark, 16,747 of
59,758 bad px (28%) have max delta only 9–16 — a small
AA/weight change could flip a meaningful share either
way, which also means small text tweaks must be
measured, not eyeballed. The rest spread across
17–255, consistent with glyph-edge differences rather
than colour-token errors.

## Actionable list for next lanes

1. Shared text stack audit vs v1: font, weight, gamma,
   hinting, subpixel treatment, dark-mode rendering.
   Highest leverage by far (~16.6k bad px/frame in the
   sidebar alone, present in all 48 frames).
2. Mono text (dock editor + terminal): metrics/weight
   vs v1; editor-dark is the worst single frame.
3. Small dense UI text (dock history/notes/pulls rows,
   find results): same AA question at 11–12px sizes.
4. Stop spending lanes on 1px layout steps for parity:
   geometry is on-ref (shift test, edge test, crops).
   Layout work should be behaviour-driven, not
   score-driven, until the rasterizer moves.
5. Expect a ceiling near the current number if text
   rasterization cannot match v1's; report that
   honestly rather than inflating. Literal 100 remains
   unreachable while AA differs.

Not release-ready: unsigned, no device test. Parity
pin-labelled `7d6028d`, latest koko main at audit.
