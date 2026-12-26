# Round 38 dock parity (vs 6b5042c refs)

Lane `feat/dock-r38`, base main `28ce2f9`.
Judge: `parity/dock/reference-6b5042c` (present, so no
3a8730e fallback). Dock region in those refs is
byte-identical to the 3a8730e refs except notes, so the
residual is ink, not structure: layout, tabs, chips and
rows land on the reference in every frame (eye-checked
editor/files/previews/history/notes/pulls/changes dark
side-by-side). Whole-frame numbers carry the sidebar
Pals section (pals lanes own it); dock region x726-1280
is the lane measure. Δ8/255, seeded CI snaps: base run
51897643138 (main), lane runs 51899541308 /
51900277886 / 51900943592, linux gate green each
(fmt + clippy `-D warnings` + test), ohmyrust audit
0 errors.

| Frame | Base whole/region | Lane whole/region |
| --- | --- | --- |
| changes light | 92.8861/97.9317 | 92.8883/97.9367 |
| changes dark | 89.9801/97.6186 | 89.9869/97.6343 |
| history light | 92.7295/97.5698 | 92.7309/97.5731 |
| history dark | 89.7235/97.0258 | 89.7321/97.0457 |
| files light | 93.5168/99.3887 | 93.5327/99.4255 |
| files dark | 90.6585/99.1862 | 90.6733/99.2203 |
| editor light | 92.6964/97.4932 | same |
| editor dark | 89.3890/96.2530 | 89.4393/96.3692 |
| pulls light | 92.8875/97.9427 | 92.8965/97.9636 |
| pulls dark | 90.0248/97.7206 | 90.0355/97.7454 |
| previews light | 93.2075/98.6742 | same |
| previews dark | 90.2687/98.2854 | 90.3048/98.3688 |
| notes light | 92.6358/97.3532 | same |
| notes dark | 89.7014/96.9748 | same |

Dock mean (14 frames): whole 91.4504 -> 91.4615,
region 97.8156 -> 97.8413. Worst frame stays
editor-dark, region 96.2530 -> 96.3692. No frame
regressed; untouched frames score identical.

Landed, each measured off the refs before editing:

- Dark syntax to Primer dark slots: entity `#d2a8ff`,
  variable `#ffa657`, constant `#79c0ff` (was the
  dark-dimmed mix `#bc8cff`/`#f0883e`/`#58a6ff`, every
  saturated family 7-13% under the editor-dark ref
  cores). Editor-dark region +0.1162.
- Selected Explorer row: ink `dim(0.78)` dark /
  `dim(0.82)` light (full text painted cores ~226/~49
  vs ref ~198/~76; 0.87 measured still over), dark
  fill wash 0.027 (ref row `#1b1b1a`, was `#1d1d1d`).
  Files region +0.0341 dark / +0.0368 light.
- Disabled kit pill dark: fill wash 0.036, label
  `dim(0.31)` (previews-dark ref fill `#1d1d1d`/core
  ~97, was `#212121`/~106). Previews-dark +0.0834.
- Inactive segmented ink `dim(0.58)` both themes
  (history strip cores ~160 dark / ~110 light vs
  ~148/~124 at 0.54/0.52). Changes/history/pulls
  region +0.003..+0.025 per frame.
- Active dock-toggle glyph alpha 0.85: score-neutral
  (128 failing px per frame either way, glyph fringe
  is renderer spread) but cores land on the ref
  (199/219/138 vs ref 193/220/135 dark).

Residual is text AA/LCD fringe: dark ink-pixel count
runs +4-5% over the refs at equal ink mass, and
global ink scaling simulates optimal at k=1.0, so no
further alpha step is honest. Not release-ready:
unsigned, no device test.
