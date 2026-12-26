# Sweep r41: other surfaces vs koko `6b5042c`

Lane `feat/sweep-r41` off origin/main `ef3c807`
(r40 merged report). Worst surfaces besides
requests/dock/terminal from that table: find
95.50, projects 95.62, transcript 95.67,
settings-general 95.83, onboarding 95.95,
settings-appearance 96.14, picker/palette 96.22.
Baseline re-measured from the r40 merged CI
51943168722 linux `snaps` artifact at `b6cfb29`
reproduces 96.1291 / 95.8648 (report: 96.1292 /
95.8648), every surface.

## Audit

Cell/band diffing the baseline snaps against the
`reference-6b5042c` frames: settings-general/
appearance rows land on the refs exactly (residual
is text AA/glyph weight; a global contrast stretch
sim measured worse both themes, dropped). Find
popover and projects menu land on the refs;
their residual is the shared transcript/sidebar
background. Two sidebar glyphs were plainly the
wrong artwork vs the refs: New chat painted a
square-plus where v1 paints chat-add (bubble +
plus, already in the set as `CHAT_PLUS` for the
project header), and the machine row painted a
laptop wedge with the status dot bottom-left
where v1 paints a monitor on a stand with the
dot bottom-right. Onboarding-light hero ink ran
greener/less blue than the ref (ink mean G +2.1,
B -3.1 over the hero region).

## Change

- New chat (sidebar), activity new-thread, and
  palette New thread use `CHAT_PLUS`; the now-dead
  square-plus `EDIT` glyph is deleted.
- `LAPTOP` redrawn as the v1 monitor-on-stand
  (stroke 1.75, Line set); machine status dot
  moves to the icon's bottom-right.
- Onboarding light Gargantua tiers fitted
  -2G/+3B (`BDBCB4/747E66/526D28` ->
  `BDBAB7/747C69/526B2B`); dark tiers untouched.

Dropped negative: palette rows sit 1px above the
refs (Resume text y303-312 vs ref 304-313 light).
A first-row `mt(1)` + list `max_h` 347->346
landed every row band exactly on the refs, but
re-rendered AA measured palette light
96.27 -> 96.01 (dark 96.17 -> 96.19); reverted,
named here. Pixel-shift simulation had predicted
positive both themes — the fringe phase, not the
band, is the cost.

## Measured (Δ8/255, whole-frame 1280x820)

After: CI 51950236015 linux `snaps` artifact at
`0d3fc99`, eye-checked sidebar icons (monitor +
dot, chat bubble) and onboarding light against
the refs. Only moved surfaces listed; machines,
tasks, schedules, and all four settings surfaces
are score-identical.

| surface | baseline | after |
| --- | --- | --- |
| find | 95.4979 | 95.5010 |
| projects | 95.6159 | 95.6190 |
| transcript | 95.6698 | 95.6730 |
| onboarding | 95.9508 (96.38/95.52) | 96.0089 (96.50/95.52) |
| palette | 96.2217 | 96.2290 |
| picker | 96.2179 | 96.2208 |
| sidebar | 97.6828 | 97.6859 |
| composer | 97.9450 | 97.9478 |
| dock | 95.0719 | 95.0750 |
| terminal | 95.3330 | 95.3361 |
| requests | 93.1125 | 93.1156 |
| 18-surface mean | 96.1291 | 96.1342 |
| per-image mean | 95.8648 | 95.8694 |

Gate: CI 51950236015 linux fmt + clippy
`-D warnings` + test + snaps green (101 scenes);
windows job still in progress at record time, no
windows claim. ohmyrust audit not re-run; diff is
glyph artwork, one dot offset, three palette
constants, one deleted glyph.

## Left (named, not hidden)

- find/projects/transcript/settings residual is
  text AA/glyph shape at matched geometry; no
  further structural gap found this sweep.
- Picker model descriptions truncate with the
  framework `…` where v1 paints `...`; fixing
  needs measured-width truncation, not attempted.
- Palette 1px row offset above (AA phase cost).
- Not release-ready: unsigned, no device test.
