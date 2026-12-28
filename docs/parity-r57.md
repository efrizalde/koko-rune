# Parity worst-surface r57 (vs v1 a29d4c6)

Lane `feat/parity-r57` off origin/main `b49f2c2`
(r55 merged 96.4077 mean / 96.0904 per-image vs
a29d4c6, worst dock 95.1386, find 95.5550,
projects 95.6700). Judge: seeded snaps from CI
`52215441257` (the r55 measure set) eye-checked
side-by-side vs `parity/*/reference-a29d4c6/`
dock-editor/find light+dark plus all seven dock
tabs dark, with Δ8 bad-pixel run/region analysis.

Audit: dock panel, find panel, and projects menu
paint are at the text-AA floor — no ≥20px bad run
inside the dock panel or find panel, fills/bounds/
active-row/header geometry exact, residual is
shared sidebar/transcript glyph phase. The one
real geometry defect in the worst (dock) frames
is chrome the dock scenes carry: the title-tab
pill and its hover tooltip, present in all 14
dock frames.

- Pill: Rune h30/radius9 painted y8-37; ref is
  y9-36 with corner insets 5/3/2/1/0 = h28/radius8.
  Both edge rows were solid fill where the ref is
  frame (269 light / 330 dark bad px per frame).
- Tooltip: Rune h25 at y42, border rows y42/y66;
  ref box is y41-67, border rows y41/y67, text ink
  y52-60 both sides (centre unchanged at h27/y41).
  Edge rows 389-405 light / 577-579 dark bad px
  per frame.

Landed: pill `h(28.0)` + `radius(8.0)` (dock-open
titlebar only), seeded tooltip `h(27.0)` at
y41. Upper bound from the r55 snaps: ~785 bad px
per dock frame (~0.075pt/frame, dock surface
95.1386 -> ~95.21 if every edge pixel lands);
corner AA will keep some, so that is a ceiling,
not a claim.

Unmeasured locally, plainly: free memory was
118-139MiB under the 12-lane swarm (< 500MiB
floor), so no local build/snap/test ran. `cargo
fmt --check` only; CI snaps + measure are the
record. Note: this touches `src/main.rs` (pill +
tooltip paint live there); projects-r56 had it
dirty at lane spawn but committed clean
(`640ba38`) before this edit, and its main.rs
hunks are in other regions (state/poll/seed/test,
one view() hunk ~50 lines above the tooltip).

Owed: CI re-measure vs a29d4c6; tooltip width
still 153 vs ref 156 (text advance, AA floor);
card border wash Δ5 under threshold, left alone.
Not release-ready: unsigned, no device test.
