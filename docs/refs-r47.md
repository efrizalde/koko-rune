# r47 measure/chase audit vs koko `7d6028d` — 2026-12-27

Independent reproduction of the r46 merged Δ8 measure,
worst-surface/frame ranking, and residual-region audit
update. Docs only, no code changes. Base origin/main
`1b48e1e`, lane `feat/refs-r47`.

Koko main checked first (01:18Z) and last (01:23Z):
still `7d6028db3a54f758dffb2b936c56197fc121367b`
(v0.5.1) = pin = refs = bundled kokod
(`src/bundle.rs` `KOKOD_PIN`, CI checkout ref). No
delta to audit, no stale-pin label owed, no chase owed.
Parity below is pin-labelled `7d6028d`, latest main.

## Refs completeness: 48/48

All six `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-7d6028d/`
dirs re-checked against `manifest.json`: sidebar 2,
transcript 2, composer 4, dock 14, r4 12, r5 14 =
**48/48 frames**, 24 light + 24 dark, every manifest
`v1_rev 7d6028db3a54f758dffb2b936c56197fc121367b`,
every file present at 1280x820 with byte size equal to
its manifest `bytes`. No missing/extra/wrong-size.

## Exact Δ8 reproduction: 96.3334 / 96.0267

Seeded snaps from CI 52036366103 `snaps` artifact
(109 scenes) at `0f28fc3`, linux job green (fmt +
clippy `-D warnings` + test + gates + snaps); windows
job still in progress at audit, irrelevant to the
measure. `1b48e1e` on top is docs-only
(`docs/report-r46-merged.md`, port-map row; its CI
52036963506 linux green, windows in progress), so the
`0f28fc3` snaps are the latest green-main app snaps.
Each frame scored Δ8/255 per channel, whole-frame
1280x820, per-frame 2dp, against
`reference-7d6028d/`. Frame mapping as r46: sidebar
selected→`sidebar-selected`, transcript
rich-bottom→`transcript`, composer draft→
`composer-draft`, model-picker→`picker-open`, dock
tabs→`dock-<tab>`, r4/r5 same-name; light unsuffixed,
dark `-dark`.

- **18-surface mean 96.3334% — 3.6666 behind**
- **per-image mean 96.0267% — 3.9733 behind**
- Reproduces `docs/report-r46-merged.md` exactly,
  every surface and frame at 2dp. Nothing projected.
- Rounding note: settings-agents-dark is exactly
  96.6250 raw (35,424 bad px of 1,049,600); the repo
  convention (xtask `compare` `{:.2}`, half-even)
  prints 96.62. Half-up would fake 96.3337/96.0269 —
  not used.

Surface ranking (worst first; light/dark):

| Surface | Score | Light | Dark |
| --- | ---: | ---: | ---: |
| dock (14 frames) | 95.1064 | — | — |
| terminal | 95.3400 | 95.49 | 95.19 |
| find | 95.5050 | 95.66 | 95.35 |
| projects | 95.6200 | 95.76 | 95.48 |
| transcript | 95.6750 | 95.81 | 95.54 |
| settings-general | 95.8300 | 95.96 | 95.70 |
| onboarding | 96.0100 | 96.50 | 95.52 |
| settings-appearance | 96.1400 | 96.21 | 96.07 |
| picker | 96.2250 | 96.34 | 96.11 |
| palette | 96.3250 | 96.47 | 96.18 |
| requests | 96.5500 | 96.67 | 96.43 |
| machines | 96.6100 | 96.73 | 96.49 |
| schedules | 96.6650 | 96.83 | 96.50 |
| settings-agents | 96.8150 | 97.01 | 96.62 |
| tasks | 96.9650 | 97.07 | 96.86 |
| settings-accounts | 96.9800 | 97.07 | 96.89 |
| sidebar | 97.6900 | 97.78 | 97.60 |
| composer | 97.9500 | 98.02 | 97.88 |

Dock tabs (light/dark): changes 95.30/94.92, history
95.10/94.62, files 95.90/95.55, editor 95.05/94.31,
pulls 95.25/94.90, previews 95.57/95.17, notes
95.13/94.72.

Worst frames: dock-editor-dark 94.31 (59,737 bad px),
dock-history-dark 94.62, dock-notes-dark 94.72,
dock-pulls-dark 94.90, dock-changes-dark 94.92,
dock-editor-light 95.05, dock-history-light 95.10,
dock-notes-light 95.13, dock-previews-dark 95.17,
terminal-dark 95.19. Nine of the ten worst are dock.
Dark is worse than light on **all 24** pairs (mean
gap 0.336, range 0.14 composer – 0.98 onboarding).

## Residual regions (update on r46)

Method: Δ8 bad-pixel masks (max channel delta > 8),
pane split rail x0-48 / sidebar x48-340 / center
x340-760 / right x760-1280, delta bands, 1px
reference-edge proximity, ±2px shift test, eye-check
of dock-editor-dark and onboarding-dark vs refs.
Scratch analysis only, nothing shipped.

Aggregate over all 48 frames: 2,001,646 bad px —
center 850,682 (42.5%), sidebar 661,512 (33.0%),
right 410,681 (20.5%), rail 78,771 (3.9%). Dark 24
carry 1,043,188 vs light 958,458. Delta bands:
9–16 = 443,040 (22.1%), 17–32 = 15.6%, 33–64 =
21.2%, 65+ = 821,829 (41.1%) — the bulk is glyph-edge
scale, not near-threshold noise, except onboarding
(below).

Per audited frame (bad px; sidebar/center/right):

| Frame | Bad px | Sidebar | Center | Right | Near-edge |
| --- | ---: | ---: | ---: | ---: | ---: |
| dock-editor-dark | 59,737 | 17,405 | 24,651 | 16,004 | 97.4% |
| dock-history-dark | 56,517 | 17,405 | 25,458 | 11,977 | 97.3% |
| terminal-dark | 50,491 | 16,509 | 23,843 | 8,416 | 96.8% |
| find-dark | 48,785 | 16,509 | 18,723 | 11,830 | 97.0% |
| projects-dark | 47,425 | 16,936 | 18,896 | 9,891 | 97.0% |
| onboarding-dark | 47,042 | 6,478 | 28,379 | 11,203 | 99.8% |
| transcript-dark | 46,800 | 16,509 | 18,723 | 9,891 | 96.9% |
| composer-light | 20,759 | 15,204 | 1,679 | 2,213 | 96.6% |

(Rail remainder ~1.0–1.7k/frame; sidebar-light
15,204 vs the recurring dark sidebar 16,509.)

Findings, unchanged in kind from r46, tightened:

- **Still rasterization, not layout.** 96.6–99.8% of
  bad px within 1px of a reference edge in every
  audited frame; ±2px shift test best at (0,0)
  everywhere. Eye-check: dock-editor-dark and
  onboarding-dark geometry/content on ref, residual
  is glyph weight/AA. 1px layout steps will not move
  these numbers.
- **Shared chrome is still the biggest lever.**
  Sidebar+center = 75.5% of all bad px; the recurring
  dark sidebar alone is 16,509 bad px in every
  transcript-chrome frame (35% of transcript-dark,
  73% of best-frame composer-light is its sidebar).
  r46→r47-measure movement is already visible here:
  that sidebar mass fell 16,567→16,509 and
  composer-light 20,816→20,759 — shared-stack gains
  land on all 48 frames at once.
- **Dock right pane is the second lever** (editor
  16,004 bad px right-pane, dense mono edge to edge;
  history/notes/pulls/changes dark 94.62–94.92 small
  dense rows). Terminal's own pane is only 8,416
  (17%) — its rank is shared chrome, not the pane.
- **Onboarding-dark is a distinct residual class:**
  widest light/dark gap (0.98), 99.8% near-edge, and
  53.3% of its bad px in the 9–16 band (25,055 of
  47,042) vs 22.1% aggregate — the ASCII backdrop
  glyphs sit just past threshold on dark. A small
  backdrop glyph alpha/weight step could flip a
  meaningful share either way; measure, don't eyeball.
  It is the one surface where a near-threshold tweak
  has outsized expected value.
- **Dark-mode gamma/weight** remains implicated:
  dark worse on 24/24 pairs, +84,730 bad px over
  light in aggregate.

Actionable order for next lanes: (1) shared text
stack (font/weight/gamma/hinting, dark first);
(2) mono metrics/weight (dock editor, then terminal);
(3) onboarding backdrop glyph alpha on dark —
measured step, near-threshold mass is concentrated
there; (4) small dense UI text (dock rows, find
results). Stop score-driven 1px layout work; literal
100 remains unreachable while AA differs, report the
ceiling honestly.

Not release-ready: unsigned, no device test. Parity
pin-labelled `7d6028d`, latest koko main at audit
start and end.
