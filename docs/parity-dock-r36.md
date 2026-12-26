# Round 36 dock parity (vs 3a8730e refs, stale vs 6b5042c)

Lane `feat/parity-dock-r36`, base main `176bad9`.
Seeded CI snaps, Δ8 whole-frame 1280x820, against
`parity/dock/reference-3a8730e` (stale: v1 has moved
to 6b5042c; no number here is a 6b5042c number).
Baseline = committed snaps at base, reproduced
byte-score-identical by CI run 51885752602 on every
frame the lane did not touch.

| Frame | Base | Lane |
| --- | --- | --- |
| changes light/dark | 95.1280/94.7309 | same |
| history light/dark | 94.9714/94.4744 | same |
| files light/dark | 95.7587/95.4094 | same |
| editor light/dark | 94.9383/94.1399 | same |
| pulls light/dark | 95.1074/94.7648 | 95.1294/94.7756 |
| previews light/dark | 95.4494/95.0195 | same |
| notes light/dark | 95.6325/95.2474 | 95.6346/95.2493 |

Dock mean (14 frames) 95.0551 -> 95.0578.
Editor tab 94.5391, worst frame editor-dark
94.1399, unchanged.

Landed, measured: the project dot (pulls/issues
rows, notes header) painted #9b8cf0 in both themes;
the refs paint #b09de9 dark / #8c74cc light. Theme
split at the three dock sites gains pulls
+0.0220 light / +0.0108 dark and notes +0.0021 /
+0.0019, no other frame moves.

Reverted after measuring worse (CI snaps vs the
same refs): editor light syntax alpha 0.90
(editor-light 94.8879) and 0.97 (94.8938) against
the 0.95 baseline 94.9383 — 0.95 stays the optimum;
editor dark code weight 450 was a no-op
(editor-dark identical 94.1399, mono face has no
450 stem). Editor residual remains text AA/LCD
fringe plus the shared sidebar/transcript columns
in frame (dock region alone fails ~3-4% of pixels;
the x<640 columns fail 7-9%).

Eye-checked editor-dark, history-dark, pulls-dark,
changes-dark, files-light, notes-dark, previews-dark
side-by-side vs the 3a8730e refs: layout, gutter,
tabs, chips land on the reference; the dot now
matches ref tone. Not release-ready: unsigned, no
device test.
