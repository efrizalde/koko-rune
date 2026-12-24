# Find parity r22 (vs koko `04b022b`)

Base `a817d5a` (96.2065% 18-surface mean vs `04b022b`),
branch `feat/find-r22`. All numbers vs
`parity/r5/reference-04b022b/` find refs, Δ8 whole-frame
1280x820, local seeded snaps `--scale 1`. Baseline
reproduced exactly (light snap byte-identical to the
committed `parity/find.png`).

## Diagnosis (measured before changing anything)

The card as a whole was already on the reference
(shift test best dx0/dy0, fills exact). The fixable
residual was 1px geometry inside the date row and
result rows, plus faint-ink alpha:

- Date-row labels (From/To/Showing) ink y103-110 vs
  ref y104-111: 1px high. The date fields themselves
  were aligned.
- Second date field x984 vs ref x985 (field 1 exact):
  the fractional "To" width rounds up in v1. Its
  placeholder bad px 480 light / 499 dark, 56/64 when
  shifted. "Showing" also preferred +1.
- Result-row "when" ink x885 vs ref x886 (role ink
  identical): fractional role width rounds up in v1.
- Faint ink (From/To/Showing/when) glyph cores ~8
  too pale light / ~4 too dark dark at dim 0.34/0.29;
  count/role cores ~5 off at dim 0.55; date
  placeholder ~3 off at dim 0.40.

## Changes (`src/rest.rs`, find bar only)

- Date labels `mt(2.0)` (nets +1 in the centred row).
- Second date field and "Showing" +1px (`ml(1.0)` on
  the field; Showing rides the row flow), result
  "when" `ml(1.0)`.
- Faint ink dim 0.38 light / 0.31 dark (one `faint`
  local), count/role dim 0.58, date placeholder
  dim 0.42. Stronger (0.40/0.33, 0.60, 0.44) and
  icon-alpha splits measured worse/net-zero and were
  reverted.

## Parity (Δ8 vs 04b022b refs)

| step | light | dark |
| --- | ---: | ---: |
| before | 95.4084 | 95.0759 |
| + 1px geometry | 95.4670 | 95.1380 |
| + ink alpha | 95.4676 | 95.1429 |
| + Showing +1 | **95.4743** | **95.1509** |

Find surface 95.2422 -> **95.3126** (+0.0704);
bad px 99,876 -> 98,398 across both frames.
Projected 18-surface mean if other surfaces are
unchanged: 96.2065 + 0.0704/18 = **96.2104** (not
re-measured).

Eye-checked light/dark card crops vs refs: v1-like,
date labels sit on the field baseline, no clipping,
no placeholder UI.

## Residual

Card bad px is now dominated by snippet/query/role
glyph AA at Δ8 (every subregion shift test best
dx0/dy0, glyph cores within ~1 of ref), the same
text-AA ceiling as other surfaces (docs/text-aa.md).
Most of the whole-frame bad px is the shared
sidebar/transcript behind the card, not find.

## Gates

- `cargo fmt --check` clean
- `cargo clippy --workspace --all-targets -- -D warnings` clean
- `cargo test --workspace`: 296 + 11 passed, 0 failed
- ohmyrust audit --changed: 0 errors (2 pre-existing
  rest.rs warnings)
- Local build hit disk quota in a fresh target dir;
  stale merged-lane target dirs (dock-r17,
  appearance-r19) were deleted to free quota, per
  the r21 precedent. Main checkout untouched.

Not release-ready: unsigned, no Grope device test.
