# Sweep r22: projects / transcript / picker / onboarding

Base `origin/main` `a817d5a` (96.2065% vs koko
`04b022b`), branch `feat/sweep-r22`. All numbers Δ8
whole-frame 1280x820 vs the `reference-04b022b` refs.
Baseline reproduced locally from seeded snaps, exact
against the committed `parity/*.png`; after numbers
from CI linux `snaps` artifact (run 51631120261,
`7207291`). Dock/terminal/find files untouched.

## Diagnosis (eye-checked vs refs, then measured)

- Picker sidebar order was wrong: `seed_picker`
  overrode the draft seed to the full profile citing
  the stale 62b5248 refs; the 04b022b model-picker
  refs carry the composer-draft order (Streaming
  second). Three sidebar rows painted in the wrong
  slots.
- Seeded GPT-6-Astra description was stale text
  ("hardest tasks"); the ref (and the fakedaemon
  catalog in `xtask/src/seed.rs`) reads "Frontier
  intelligence for the most demanding work".
- Picker rail provider marks were generic glyphs
  (knot/square/pi/cube/A/swirl placeholders) while
  settings already paints the real v1 `ProviderMark`
  brand paths. Ref mark ink runs ~1.5x ours, bbox
  14px at x685-698 with labels at x707.
- Picker ink dims off core-luminance: rail labels and
  Favorites too light (dim 0.52/0.55 vs ref ~0.60),
  model descriptions and search placeholder too dark
  (0.45/0.50 vs ref ~0.34/0.42), Add Provider a
  touch dark (0.72 -> 0.70).
- Transcript edited-card: "Undo" too dark in light
  only (core 125 vs ref 143; dark already matched),
  "generated" pill word too light both themes
  (dim 0.31 -> 0.38). Titlebar "Hand off" a touch
  light (0.68 -> 0.72).
- Onboarding lockup: headline ink bbox sat 1px right
  of the ref (x312-969 vs 311-968); subline and
  caption ink heavier than ref (mean ink +8%/+23%),
  dims 0.62 -> 0.57 and 0.45 -> 0.38.
- Measured and rejected: painting the real Claude
  brand path in the sidebar/titlebar/chip. v1's mark
  at those sizes is the soft asterisk; the spiky
  settings path cost projects/transcript ~0.03 each
  (sidebar region +307 bad px light). Claude keeps
  the asterisk everywhere; the other providers take
  the real marks in the picker rail / composer chip /
  orbital / usage ring via `agent_mark_sized`.

## Changes

- `src/main.rs`: picker seed keeps composer order;
  Astra description corrected; `agent_mark_sized`
  delegates to `settings::provider_mark` boxed at
  size+1 (Claude asterisk excepted), dead generic
  glyphs deleted; picker ink dims; Hand off dim.
- `src/transcript.rs`: Undo dim theme-split,
  generated dim.
- `src/onboarding_hero.rs`: headline recentred
  (`ml(-2)`), subline/caption dims.
- `parity/{projects,transcript,picker-open,
  onboarding}{,-dark}.png` refreshed from the CI
  snaps.

## Parity (Δ8 vs 04b022b refs)

| surface | before L/D | after L/D | mean |
| --- | --- | --- | --- |
| projects | 95.4915 / 95.1823 | 95.4954 / 95.1889 | 95.3369 -> **95.3422** |
| transcript | 95.6291 / 95.3400 | 95.6330 / 95.3467 | 95.4846 -> **95.4899** |
| picker | 95.7491 / 95.5353 | 96.1502 / 95.9173 | 95.6422 -> **96.0338** |
| onboarding | 95.9248 / 95.1077 | 95.9612 / 95.1438 | 95.5163 -> **95.5525** |

Picker +0.3916 is the lane win; it leaves the
95.3-95.6 band. Shared-frame neighbours checked
against their refs: sidebar-selected 97.7564 ->
97.7568 light, composer-draft 97.8597 -> 97.8578
(chip mark box, -0.0019, noise-level). Projected
18-surface mean if other surfaces unchanged:
96.2065 + (0.0053+0.0053+0.3916+0.0362)/18 =
**96.2309** (not re-measured whole).

Eye-checked picker light and onboarding dark from
the CI snaps vs refs: rail brand marks, Streaming
second, Astra truncation, and lockup all land on
the reference; no placeholder UI.

## Residual

- Projects/transcript residual is the shared
  sidebar+prose text-AA fringe (docs/text-aa.md);
  no structural delta left at this sweep depth.
- Onboarding dark still trails light by 0.82 (disk
  centre + headline AA, per docs/onboarding-r21.md).
- Picker effort globe still flatter than v1's
  rendered globe (docs/picker-r19.md).

## Gates

- CI linux run 51631120261 success: fmt, clippy
  `-D warnings`, test, language boundary, snaps.
  (Local build link starved under shared CPU;
  measured from CI snaps, baseline local-exact.)
- ohmyrust audit: 0 errors (56 pre-existing
  warnings: LARGE_FILE_LOC / CLONE_DENSITY /
  RAW_BOOL_PARAM).
- Windows job of the same run in progress at
  doc time.

Not merged, per lane instruction. Not
release-ready: unsigned, no Grope device test.
