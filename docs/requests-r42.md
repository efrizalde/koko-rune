# Requests parity r42 (card geometry on ref rows)

Lane `feat/req-r42` off origin/main `4f67de0` (r41
merged report). v1 judge / ref pin `6b5042c`
(`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`, v0.5.0),
re-verified at lane start and end; no chase owed.
The r40 worst surface (93.1100) was already closed by
r41's empty-Pals seed (96.4100); this lane works the
residual card geometry r41 named as text AA.

## Audit first

Region split on CI snaps at `4f67de0` vs
`reference-6b5042c`: sidebar 93.51/92.97 light/dark
(shared with every scene — sidebar-selected's sidebar
region scores identically), main pane 97.47/97.36.
Pixel sampling of the main pane found real geometry
off by one, not just AA:

- Card left border x423 vs ref x422, right border
  x1157 both: card 735 wide, ref 736 (composer width).
- Header tile/badge/folder chip, well mono text,
  option badges 2/3 and hint kbd all painted 1px low
  (badges y577/613/648 vs ref y577/611/647).
- Sidebar bell carried an unconditional yellow unread
  dot; the 6b5042c refs paint a bare bell and no
  unread-notification state reaches the sidebar.
- After the width fix, body content sat x438-1141 vs
  ref x439-1140: the 16px inset counts the border in
  v1, so the body inset is 17.

## Change

- Requests column/card/restore notice 735 -> 736 wide;
  slivers scale with it. Body `px` 16 -> 17.
- Header row `mt(-1)`, well `mt` 9 -> 10 and padding
  12/9 -> 11/10: tile, badge, chip and well text on
  ref rows, well box unmoved.
- Option rows: highlighted 32 tall, plain rows 36,
  no gap/margin (was 32 + gap 2 + mb 1): badges land
  y577/611/647, highlighted fill still y570-601.
  Hint `mt` 8 -> 6 and body `pb` 12 -> 13 keep the
  hint kbd at y682-699 and the card y451-714
  (bottom-anchored stack; measured, one intermediate
  CI snap had the card 2px low and was corrected).
- Bell unread dot removed (shared sidebar; every
  scene gains the same ~0.01).

## Measured (Δ8/255, whole-frame 1280x820)

Before: CI 51958988811 linux `snaps` at `d4aa46a`
(r41 merged; `4f67de0` is docs-only on top). After:
CI 51964286117 linux `snaps` at `a3ee109`, compared
with `xtask compare` against
`parity/r4/reference-6b5042c/requests-{light,dark}`.
Exact figures from bad-pixel counts over 1,049,600.

| frame | before | after |
| --- | --- | --- |
| requests light | 96.52 (96.5180) | 96.67 (96.6672) |
| requests dark | 96.30 (96.2997) | 96.43 (96.4277) |
| requests mean | 96.4088 | 96.5475 |
| sidebar region light | 93.51 | 93.52 |
| sidebar region dark | 92.97 | 92.98 |
| main pane light | 97.47 | 97.66 |
| main pane dark | 97.36 | 97.52 |

Mean +0.1387. Guard: sidebar-selected from the same
artifact scores 97.78/97.60 vs its 6b5042c refs
(97.77/97.60 at r41 merged) — bell dot only, no
shared-sidebar regression. Eye-checked requests
light + dark CI snaps against the refs: card edges,
slivers, header tile/badge/chip, well, option rows,
hint/kbd and bare bell all land on the refs.
Residual is text AA/glyph phase (sidebar rows,
card option/hint text, composer placeholder) and
the composer tab notch/shadow, not requests
geometry.

Gate: CI 51964286117 linux green — fmt, clippy
`-D warnings`, workspace test, no-JS/Python gate,
snaps (windows job still in progress at record
time, no windows claim). Local `cargo fmt --check`
clean; ohmyrust audit 0 errors. Not merged; not
release-ready: unsigned, no device test.
