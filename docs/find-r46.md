# Find parity + item_id r46

Lane `feat/find-r46` off origin/main `09a1116`
(r45 merged report: 96.3308% mean vs koko
`7d6028d`, find 95.5000 = 95.65/95.35 light/dark).
v1 judge / ref pin `7d6028d`,
`parity/r5/reference-7d6028d/find-{light,dark}`.

## Audit first (eye-check)

Before snaps: CI 52024287422 linux `snaps` artifact
at `45cafa5` (the r45 merged measure), eye-checked
light + dark whole-frame and panel crops
(810,48-1262,226, 2x) against the refs. Panel
geometry lands exactly: panel bg x817-1252 /
y56-217, query field y62-99, selected row
y124-168, all identical ref vs ours both themes.
Flat inks exact too (panel 242,241,236 / 46,46,46;
field 234,233,228 / 58,58,58) except one: the
light active-row fill painted 233,232,228 against
ref 234,233,228 (wash 0.035 over panel
242,241,236; 0.033 lands exact, dark 53 over 46
stays 0.035). Panel Δ8 residual rows are the
snippet/query text lines only (y74-75, 154-160,
198-204) — glyph AA, no structural band. Whole-
frame residual lives outside the panel (sidebar
93.36/92.79, body 95.73/95.46) — other lanes'
surfaces, not find code.

Owed-behaviour verification (r36/r38/r42 list,
checked in code at `09a1116`):

- Older-history paging: still seam only
  (`needs_older_page`/`MAX_FIND_PAGES` dead-code
  gated in transcript/search_rpc, no daemon page
  load wired to a find jump).
- Closing-find position restore: absent (no
  pre-open reading position is recorded).
- Folded code expansion: absent (jump opens the
  work fold only, `jump_to_target`).
- UTC dates: still UTC-midnight bounds + ISO-date
  row labels (no tz database).
- `item_id` parsing: missing — `FindHit` dropped
  it, so same-part grouping and search-hit
  resolution keyed on `seq`+`part` (named in
  docs/search-r5.md). This lane takes it: smallest
  complete owed item, inside find/search modules.

## Change

- `search_rpc`: `FindHit.item_id` parsed (blank =
  unreported); `FindTarget.item_id` carried.
  `target_of` occurrence counts prior hits of the
  same item+part (one seq can hold several items;
  counting another item's matches pointed at the
  wrong occurrence), `seq`+`part` fallback when
  either side lacks an id. `resolve_search_hit`
  takes `matched_item_id`: a message-part hit with
  a different `item_id` at the matched seq no
  longer resolves as the promised message; id-less
  hits (older daemon) keep the seq fallback.
- `rest`: `FindJump` carries `matched_item_id`
  from the search jump target into resolution;
  seeded/test `FindHit` literals gain `item_id`.
- Dropped negative: active-row wash light
  0.035 -> 0.033 painted the exact ref ink
  (234,233,229 vs ref 234,233,228) but Δ8 fell
  (below) — glyph AA over the row crosses more
  thresholds than the 1/255 fill error cost.
  Reverted; wash stays 0.035 both themes.
- `transcript`: test `FindTarget` literal only.
  No palette files touched.

## Measured (Δ8/255, whole-frame 1280x820)

Before (CI 52024287422 snaps at `45cafa5` vs
`reference-7d6028d`, reproducing the r45 numbers):
find light 95.6509, dark 95.3465, mean 95.4987
(95.65/95.35 at 2dp). Panel 816,54-1256,220:
96.1323 light / 95.6654 dark.

Wash-step attempt (CI 52027175080 linux snaps at
`de9f64c`, linux fmt/clippy/test/snaps green):
find light 95.6420 (-0.0089), panel 96.0036
(-0.1287), dark unchanged 95.3465 / 95.6654.
Negative, reverted as above; the shipped lane is
behaviour-only. Final (CI 52028168800 linux
snaps at `573057e`, linux fmt/clippy/test/snaps
green, eye-checked light): find 95.6509 /
95.3465, panel 96.1323 / 95.6654 — exactly the
before numbers, no regression. ohmyrust audit
0 errors / 96 warnings, same as the r45 merged
baseline. Windows job still in progress at
record time, no windows claim.

## Left (named, not hidden)

- Older-history paging, closing-find position
  restore, folded code expansion, local (not UTC)
  dates, placement third-down, reading-row first
  jump — unchanged, verified above.
- Not release-ready: unsigned, no device test.
