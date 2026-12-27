# Round 53 dock: split paint + find lighting (vs 7d6028d)

Lane `feat/dock-r53`, base origin/main `4ac3d56`.
Judge: v1 `7d6028d` (pin = refs = bundled kokod)
`dock/SplitDiff.tsx` + `dock/UnifiedDiff.tsx` +
`dock/WordDiff.tsx` + theme.logic derived tokens,
read as text; seeded refs `parity/dock/
reference-7d6028d`, Δ8/255 whole frame 1280x820.

## Parity audit first (measured, not assumed)

Seeded CI snaps from merged-main run 52102523187
(r52 report: same paint as `4ac3d56`) reproduce the
r52 dock numbers exactly, per frame light/dark:
changes 95.3433/94.9506, history 95.1369/94.6630,
files 95.9354/95.5454, editor 95.0624/94.2760
(worst frame editor-dark, 60079 fails), pulls
95.3196/94.9163, previews 95.6412/95.2087, notes
95.1930/94.7444; dock mean 95.1383 over 14 frames.

- Eye-checked editor/history/notes/pulls/changes
  dark side-by-side vs refs: layout, content, counts
  match; residual is stem/fringe AA.
- Integer-shift sim over the dock region: (0,0) best
  on every tab/theme; ±1px roughly doubles fails.
  No layout step left in the seeded frames.
- Flat-flat audit: the only locally-constant pixels
  past Δ8 (196/frame, identical all 14) sit left of
  the dock (x<=731, sidebar/transcript); dock-region
  flat fills are on-token (<=5 channels, inside Δ8).
- Warm-ink sim (dark `dim` hue FCFCFC -> F1F0EA,
  raw and luminance-compensated) loses ~430-900
  fails/frame: the neutral ink is calibrated, not a
  token miss. Not touched.

So the seeded dock frames are at the text-AA floor
(r46/r49, re-verified). The paint gaps left are in
the unseeded diff body, against v1 source:

## Landed

- Split rows paint v1's 12px/19.8 mono (plain and
  word-diff segments); they painted the unified
  body's 13/21.45, so split rows sat a size and a
  pitch too large. Blank pad cells 19.8 to match.
  Unified stays 13/21.45 (`WordUnifiedDiff`).
- Find-match row lighting in split (owed since
  r48): a cell whose line contains the trimmed
  query, case-insensitive, paints
  `--color-background-elevated-secondary` in place
  of its add/del wash, per cell as v1. Query reaches
  split only, and only while searching (seeded
  scenes never search).
- Hunk headers paint that same token instead of a
  flat wash 0.04: at the default contrast it is ink
  alpha 0.04 light / 0.006 dark (theme.logic
  derived tokens + contrast curve at 0), so dark
  hunk headers were ~7x too strong.
- Unit test pins the find-lit predicate (case,
  blank query lights nothing).

Seeded scenes never open the diff tab and never
search, so seeded paint is unchanged by
construction, and the lane CI snaps (52165554300,
linux green: fmt + clippy `-D warnings` + test +
snaps) measure it: Δ8 delta 0px on all 14 dock
frames, dock mean 95.1383, editor-dark 94.2760
(60079 fails) — flat, no regression, no gain
claimed. Eye-checked lane editor-dark vs ref:
identical layout/ink, residual text AA. Local
clippy/test quota-blocked on this VM (disk quota
exceeded, swarm live); fmt clean and ohmyrust
audit 0 errors locally, CI is the gate record.
Split/find paint has no v1 judge frame; visual
check owed on device.

Owed still (behaviors-r49 §5): rich-markdown/
binary diff previews, commit-history picker,
preview-tab semantics, multi-buffer tabs / dock
resize, notes page, settings-search entry for
autosave/delay.

Not release-ready: unsigned, no device test.
