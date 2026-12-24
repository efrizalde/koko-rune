# Sweep r25: projects / transcript / onboarding / general / picker

Base `origin/main` `2962731` (96.2393% vs koko
`04b022b`), branch `feat/sweep-r25`. Dock / rest /
terminal / find files untouched. All numbers Δ8
whole-frame 1280x820 vs the `reference-04b022b` refs,
local seeded snaps `--scale 1`. Baseline reproduced
locally from `origin/main` in this worktree; note the
committed `parity/transcript*.png` and
`parity/picker-open*.png` were stale vs main (local
base transcript 95.5603 / picker 96.1042, not the
committed-snap 95.4899 / 96.0338), so deltas below are
local-base to local-after, exact.

## Diagnosis (eye-checked vs refs, then measured)

- Onboarding lockup sat right of the ref: subline ink
  x357-922 vs ref 355-920, ghost row +1, CTA pill
  x553-726 vs ref 552-727.
- Settings-general control column painted 2px right
  (triggers/switches right edge x1112 vs ref 1110;
  `setting_row` pr 17) and switch pills 1px low
  (y568 vs 567). Nav icons were wrong shapes vs the
  ref: curved back arrow, briefcase robot, mains
  plug, lone wrench, puzzle piece, bare monitor,
  download tray, floppy disk.
- Picker effort thumb was a flat disc + wireframe
  glyph — the biggest single picker cluster (~635
  bad px >40); ref is a dark-teal ring around a
  glossy mint sphere. Effort icons were 13px and
  ~5px right with no divider (ref: 12px, bolt x1062,
  sparkle x1089, divider x1110, refresh x1122).
  Rail marks: omp π was a pink serif letter (ref:
  blocky magenta-to-violet gradient), Antigravity
  an A-frame (ref: blue rainbow arc).
- Transcript/projects: composer Ask chip painted an
  open shackle; ref lock is shut. Title weight 500
  was tried and measured worse (+79/+98 bad px in
  the title band), reverted — 400 stays.
- No block shifts anywhere (shift search ±2px found
  nothing >200 bad px); ink cores already exact on
  prose/descriptions/labels. Residual is text-AA
  fringe (docs/text-aa.md) and sidebar truncation
  glyph widths ("rel..." vs ref "rele...").

## Changes

- `src/onboarding_hero.rs`: subline column `ml(-4)`,
  ghost row `ml(-2)`, CTA pad 23/13.
- `src/settings.rs`: `setting_row` pr 19, switch
  `mt(-1)`; nav glyphs redrawn to ref shapes (bot,
  cable, crossed tools, plug, monitor+phone,
  tray-plus, hard drive, straight back arrow);
  omp π as gradient blocks, Antigravity rainbow arc.
- `src/main.rs`: effort globe layered ring/sphere/
  bands/orbit, effort icons 12px on ref rhythm with
  divider, closed-lock glyph for the Ask chip.
- `parity/{projects,transcript,onboarding,
  settings-general,picker-open}{,-dark}.png`
  refreshed from the local snaps.

## Parity (Δ8 vs 04b022b refs, local base -> after)

| surface | before L/D | after L/D | mean |
| --- | --- | --- | --- |
| projects | 95.5606 / 95.2647 | 95.5600 / 95.2641 | 95.4126 -> 95.4121 |
| transcript | 95.6982 / 95.4224 | 95.6976 / 95.4219 | 95.5603 -> 95.5597 |
| onboarding | 95.9612 / 95.1438 | 96.3479 / 95.4750 | 95.5525 -> **95.9115** |
| general | 95.9152 / 95.6488 | 95.9843 / 95.7240 | 95.7820 -> **95.8541** |
| picker | 96.2154 / 95.9930 | 96.2358 / 96.0096 | 96.1042 -> **96.1227** |

Onboarding +0.3590 is the lane win (subline recentre
is most of it); general +0.0721 (control column
-669/-747 bad px light/dark), picker +0.0185
(globe box 857 -> ~700 bad px, effort icons
335 -> 261). Projects/transcript -0.0006: the shut
lock is the ref shape but Δ8-neutral (+6 bad px in
the footer band); kept for shape honesty, named
here. Projected 18-surface mean if other surfaces
unchanged: 96.2393 + (0.3590+0.0721+0.0185
-0.0006-0.0006)/18 = **96.2642** (not re-measured
whole; dock/terminal/find lanes in flight).

Shared-frame neighbours vs local base: appearance
+0.0032, agents +0.0045, accounts +0.0018,
schedules 0.0000, requests -0.0005, sidebar
-0.0006, composer -0.0003 — no neighbour regressed
beyond lock-shape noise.

Eye-checked onboarding dark, settings-general
light, picker globe/nav crops vs refs: lockup,
nav shapes, controls and globe land on the
reference; no placeholder UI. Globe bands still
read flatter than v1's rendered sphere.

## Gates

- `cargo fmt --check` clean.
- `cargo clippy --workspace --all-targets --
  -D warnings` clean (local).
- `cargo test --workspace`: 297 + 11 passed
  (`nav_glyphs_match_ref_marks` updated to the
  04b022b marks).
- ohmyrust audit: 0 errors (pre-existing warnings
  only: LARGE_FILE_LOC / CLONE_DENSITY /
  RAW_BOOL_PARAM).
- Branch CI on push (linux fmt/clippy/test/
  no-JS/Python/snaps + windows).

Not merged, per lane instruction. Not
release-ready: unsigned, no Grope device test.
Literal 100.00% is not reachable (text AA fringe).
