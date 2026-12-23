# Dock editor/history + accounts/requests row structure (round 7, vs 49fe014)

Base `0f2e72f` (round-6 report: 18-surface mean 95.11,
per-image 94.60 vs `reference-49fe014/`). Local seeded
snaps, Δ8 whole-frame 1280x820, light/dark. Local snaps
byte-size match the CI snaps at base, so local Δ8 is the
CI number.

| surface | base | lane |
| --- | ---: | ---: |
| settings-accounts | 95.29/95.18 | 96.45/96.38 |
| requests | 94.70/94.37 | 95.81/95.65 |
| dock-history | 92.84/92.50 | 92.95/92.61 |
| dock-editor | 92.21/91.91 | 92.25/91.96 |
| dock-changes | 93.30/— | 93.29/92.97 |

Guard surfaces unchanged or up: settings-general 94.14,
settings-appearance 95.03, settings-agents 95.67,
schedules 96.30, picker 94.69; composer-draft 97.13,
transcript 94.61, sidebar-selected 97.11 (footer-tab
border fix). Eye-checked accounts/requests light vs
refs: row structure reads v1-like, no clipping.

Structural fixes, all measured off the refs:

- **Accounts left**: pane pad 12 -> 7 (selected row
  x458-690, tile x465, name x502), provider pitch
  81-83 -> 79 (ink y156/235/313/393), card min_h 420
  (bottom y560).
- **Accounts right**: pad 24 -> 22/20 (header tile
  y162-201 x722, inner cards x721-1106), Machines row
  h33 -> h44 at y247-290 (was y253-285), settings card
  y313-448 with compact rows fixed h45 + divider
  mb-1 overlap (dividers y358/403; switch/button/
  select rows previously 43/51/50 tall).
- **Requests**: card stack was +3 low and 5 short.
  Gap under card removed (bottom y714, composer y716),
  hide row mt+2, well mt9 pt12/pb9 (y524-559), body
  pb13: front card y451-714, options y570/602/634,
  hint ink y686, slivers y443/447. Sliver borders now
  fade with sheet alpha (top rows 234/227 light vs ref
  232/230; was 225/221). Composer footer tab loses its
  top border and gains h36 (white through y758, bottom
  border y794), which also lifts every composer scene.
- **Dock history**: Commit source paints no env divider
  in the history refs (no line at y421, strip y429);
  a spacer keeps the strip row. Changes divider mb5
  (line y421, strip y430). Caption pt2 (ink y466).
  Changes light -0.01 is the caption/divider trade;
  history +0.11/+0.11.
- **Dock editor**: gutter digits mono (two-digit numbers
  x754-766 as in refs, was 757-766 proportional), live
  gutter too. Code column/centroids were already exact;
  residual is text AA/LCD fringe (`docs/text-aa.md`).

Reverted after measuring worse: compact rows h44
(accounts -0.04), caption mt-1 (history -0.49, shrinks
the row). Not release-ready: unsigned, no device test.
