# Round 13 dock history/editor (vs 49fe014 refs)

Lane `feat/dock-hist-editor-r13`, base main `9a394c9`
(merged in first; no `src/dock.rs` conflict). Koko
main has since moved to `d80a6a2`; every number here
is against the `parity/dock/reference-49fe014` refs,
labelled as such, not against latest main. Local
seeded snaps `--scale 1`, Δ8 whole-frame 1280x820,
light/dark; local base snaps match the committed
parity PNGs exactly.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 93.2057/92.8611 | 93.2057/92.8611 |
| dock-history | 93.7992/93.4937 | 93.8416/93.5511 |
| dock-changes | 94.1951/93.8702 | 94.2365/93.9367 |
| dock-files | 95.0860/94.8157 | 95.0863/94.8159 |
| dock-pulls | 94.2673/94.0526 | 94.2673/94.0526 |
| dock-previews | 94.4097/94.1784 | 94.4097/94.1784 |
| dock-notes | 94.8374/94.5729 | 94.8374/94.5729 |

Dock mean (14 frames) 94.1175 -> 94.1324; no guard
below base.

Landed, measured (finished from the timed-out
worker's dirty `src/dock.rs`):

- **Environment rows**: pr 8 -> 10 (trailing ink
  ends 2px left, on the refs), glyph mt -0.5,
  label pt 1 -> 1.5, trailing ink dim 0.62 ->
  0.59 dark / 0.575 light.
- **Commit sub-line** ("1 staged only…") dim
  0.55 -> 0.31/0.38; **commit meta** and history
  detail light dim 0.35 -> 0.38 (dark kept).
- **Changes**: diff-display icon dim 0.68 ->
  0.55/0.575, source caption dim 0.34 -> 0.31/0.38.
- **Search-field icon** dim 0.45 -> 0.30/0.34
  (files +3/+2 diff px, nothing else moved).

Audited from the same dirty diff and dropped,
measured worse:

- Editor/code gutter line numbers dim 0.32/0.38 ->
  0.59/0.575: editor -0.089/-0.142 (ref gutter
  core ~154 light already matched at 0.38).
- Inactive file-tab icon/label dim 0.62 ->
  0.32/0.38: editor -0.009/-0.009, no other
  surface moved.
- `lane_color = node_color` alias in `commit_row`:
  no-op, not kept.

Eye-checked history light + changes dark crops vs
refs: v1-like, env/trailing/caption geometry on
the refs, no clipping. Residual is text AA/LCD
fringe (editor code and history subject bands are
the densest; ~2/3 of editor diff px sit in the
shared sidebar/transcript/composer columns, not
the dock). Not release-ready: unsigned, no device
test, refs still 49fe014 while koko main is
d80a6a2.
