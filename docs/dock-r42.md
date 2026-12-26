# Round 42 dock parity (vs 6b5042c refs)

Lane `feat/dock-r42`, base main `4f67de0`. Judge:
`parity/dock/reference-6b5042c`. Δ8/255, seeded CI
snaps: base run 51945925897 (r41 lane; dock code
identical to base main — no `src/dock.rs` change
between it and `4f67de0`), lane run 51962636376
(linux green: fmt + clippy `-D warnings` + test +
snaps). Dock region x726-1280 is the lane measure;
whole frame beside it (whole also carries sidebar
changes landed since the base run, +341px/frame,
not this lane).

| Frame | Base whole/region | Lane whole/region |
| --- | --- | --- |
| changes light | 95.2435/97.9909 | 95.2471/97.9909 |
| changes dark | 94.8538/97.6933 | 94.8565/97.6933 |
| history light | 95.0861/97.6272 | 95.0897/97.6272 |
| history dark | 94.5991/97.1046 | 94.6018/97.1046 |
| files light | 95.8962/99.4990 | 95.8999/99.4990 |
| files dark | 95.5453/99.2907 | 95.5479/99.2907 |
| editor light | 95.0515/97.5473 | 95.0552/97.5473 |
| editor dark | 94.3063/96.4282 | 94.3090/96.4282 |
| pulls light | 95.2517/98.0177 | 95.2553/98.0177 |
| pulls dark | 94.9025/97.8044 | 94.9052/97.8044 |
| previews light | 95.5627/98.7283 | 95.5736/98.7450 |
| previews dark | 95.1718/98.4278 | 95.1755/98.4303 |
| notes light | 94.9909/97.4073 | 95.0414/97.5156 |
| notes dark | 94.5684/97.0338 | 94.6374/97.1870 |

Dock mean (14 frames): whole 95.0736 -> 95.0854,
region 97.9001 -> 97.9201 (+0.0200). Worst frame
stays editor-dark, region 96.4282 unchanged. No
dock frame regressed; region-identical frames
differ from base only by the 341 sidebar px.

Landed, measured off the refs before editing with
per-box Δ8 ink-scale simulation:

- Thread-note placeholder ink dim 0.31 -> 0.27:
  it painted ~13% over the ref cores (ours ~100 vs
  ref ~89 dark); ink scale k=0.87 cuts
  placeholder-box fails 793 -> 99 dark and
  531 -> 37 light. Note-editor body placeholder
  likewise (same token, unseeded). Notes region
  +0.1532 dark / +0.1083 light as landed.
- Artifact-path placeholder dim 0.45 -> 0.43
  (k=0.95; previews light field-box fails
  690 -> 623, dark neutral). Previews region
  +0.0167 light / +0.0025 dark as landed.

Simulated and dropped as not positive: a 128x40
grid ink-scale scan over all 14 dock frames found
no other cell with a >90px gain at k=0.85/0.9/
1.1/1.15; editor syntax/neutral/channel scaling,
tab strip, search fields, tree icons, segmented
control, env rows and pulls chips all optimal at
k=1.0; integer translation optimal at (0,0) every
frame; previews dark field fill to #232323
simulated worse (field-box fails 656 -> 673 at
best placeholder rescale). Editor residual stays
text AA/LCD fringe with no honest alpha step left.

Eye-checked notes-dark side-by-side vs the ref:
placeholder weight now lands on the reference.
ohmyrust audit --changed PASS 100/100, 0 errors.
Not release-ready: unsigned, no device test.
