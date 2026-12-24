# Round 17 dock editor/history/changes (vs 8b581ff refs)

Lane `feat/dock-editor-r17`, base `origin/feat/refs-8b581ff`
`de17c8b`. Koko main re-verified at lane start: `8b581ff`
(ls-remote), so every number here is against
`parity/dock/reference-8b581ff`, labelled as such.
Local seeded snaps `--scale 1`, Δ8 whole-frame 1280x820,
light/dark (local painter differs a step from CI snaps,
so base is local too; committed-snap means vs 8b581ff
were editor 92.95, history 93.64, changes 94.025,
dock 94.099 per docs/refs-8b581ff.md).

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 93.1923/92.6932 | 93.2160/92.7070 |
| dock-history | 93.8371/93.5413 | 93.8389/93.5900 |
| dock-changes | 94.2320/93.9270 | 94.2329/93.9883 |
| dock-files | 95.0818/94.8062 | 95.0818/94.8062 |
| dock-pulls | 94.2629/94.0429 | 94.2629/94.0429 |
| dock-previews | 94.4052/94.1687 | 94.4052/94.1687 |
| dock-notes | 94.8329/94.5632 | 94.8329/94.5632 |

Dock mean (14 frames, local) 94.1133 -> 94.1241;
guards byte-identical bad-px counts.

Salvaged from the cancelled round-15 worker's dirty
`src/dock.rs` (measured vs 4f45f35 refs there), each
piece re-measured positive here against the 8b581ff
refs before keeping; nothing else taken:

- **Filter field 7px too wide.** Ref field ends x1256
  in changes/history, ours x1263 at the header padding
  edge; `mr7` on the filter search.
- **Generated chip fill.** Ref `#e9e8e2`/`#171717`;
  wash 0.05 painted `#e6e5df`/`#212121`, the dark pill
  visibly lighter than v1's near-invisible one.
  Explicit hues.
- **Graph lane/node ink.** Ref cores `#b0afab` light /
  `#525250` dark; dim 0.30 painted `#adaca8`/`#5b5b5b`.
  Dim split 0.285/0.265 lands both cores exact.
- **Current/All segmented pad 8 -> 7.5.** Ref track
  x1172-1262, Current ink x1182-1223; pad 8 sat the
  track 2px left and 2px wide.
- **Editor syntax ink alpha 0.95 light** (dark kept
  1.0): hinted solid stems vs v1 LCD spread.
- **Editor plain ink dark dim 0.95 -> 0.94** (light
  keeps the text token; light dim measured worse in
  round 15).

Eye-checked editor light and history dark lane snaps
vs the 8b581ff refs: v1-like, chip/graph/field/segment
geometry on the refs, no clipping. Residual is text
AA/LCD fringe plus the shared sidebar/transcript/
composer columns in the same frame; no flat-fill or
geometry mismatch remains in the dock region.
Not release-ready: unsigned, no device test.
