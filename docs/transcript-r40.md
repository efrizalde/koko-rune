# Transcript/composer parity r40 (vs 6b5042c refs)

Lane `feat/transcript-r40`, base main `885522e`.
Judge: `parity/transcript/reference-6b5042c` +
`parity/composer/reference-6b5042c` (v1 `6b5042c`
v0.5.0). Δ8/255, whole-frame 1280x820. Baseline:
committed `parity/*.png`, reproducing the r37 measure
exactly (transcript 92.065, draft 94.245, picker
92.515). Lane: CI 51933365002 linux `snaps` artifact
at `eb99b74` (linux green: fmt + clippy `-D warnings`
+ test + snaps; windows in progress at record time).

## Audit first

Region scores proved where the drop lived: transcript
body (308,0-1280,820) 96.56/96.38 light/dark and
draft body 99.50/99.47, while the sidebar
(0,0-308,820) scored 83.67/72.67 (transcript) and
83.66/71.73 (draft). Eye vs the refs: the seeded
transcript/composer scenes omitted the empty Pals
section ("Pals / No Pals yet") every 6b5042c ref
sidebar carries, so all project/recents rows sat a
section-height above the ref and an extra Recents row
showed at the cut. Same fixture gap projects (r38),
find and terminal (r39) already seeded past; the
find-r39 doc named transcript/composer as remaining.
Transcript/composer paint itself was not the drop, so
no transcript.rs/composer paint code was touched.

## Change

- `seed_transcript_ref` (tail/top/work scenes),
  `seed_draft` (draft + model-picker) and
  `seed_composer` (typed) call `seed_pals_empty`
  before seeding, like projects/find/terminal.
  Dock/palette backgrounds keep their own lanes'
  seeding; no other scene moves.
- Live behaviour unchanged: the section already
  paints when the daemon reports Pals support; the
  seeded scenes now match the connected-daemon state
  the refs were captured in.
- Scroll fix untouched: `src/transcript.rs`
  `items_start`/`stick_bottom` unchanged (Grope's
  unscrollable-chat fix); frame test
  `seeded_transcript_composer_scenes_carry_empty_pals_section`
  guards `pals-header` + `project-block-0` painting
  in transcript/draft/picker/typed scenes and
  `transcript-scroll`/`transcript-column` still
  painting.

## Measured (Δ8/255)

| frame | baseline | lane |
| --- | --- | --- |
| transcript light | 93.46 | 95.80 |
| transcript dark | 90.67 | 95.53 |
| transcript mean | 92.065 | 95.665 |
| transcript sidebar light/dark | 83.67/72.67 | 93.34/92.78 |
| transcript body light/dark | 96.56/96.38 | 96.58/96.41 |
| draft light | 95.69 | 98.01 |
| draft dark | 92.80 | 97.87 |
| draft mean | 94.245 | 97.94 |
| draft sidebar light/dark | 83.66/71.73 | 93.27/92.76 |
| draft body light/dark | 99.50/99.47 | 99.51/99.49 |
| picker light | 94.00 | 96.32 |
| picker dark | 91.03 | 96.10 |
| picker mean | 92.515 | 96.21 |
| picker sidebar light/dark | — | 93.27/92.76 |
| picker body light/dark | — | 97.29/97.16 |

Body scores are unchanged within base drift
(+0.01..+0.03) — the whole gain is sidebar geometry.
Eye-checked transcript-dark and composer-draft-dark
lane snaps against the refs: Pals/No Pals yet above
Projects, project rows and the Recents cut land on
the reference, edited-files card/composer unchanged.

Residual: sidebar text AA/glyph shapes (~93 sidebar
region), transcript body text AA (~96.5), and one
small composer-footer icon difference under the
draft composer (ref paints two icons, ours one;
inside the 99.5 body score, not chased this lane).

Gate: CI 51933365002 linux fmt + clippy
`-D warnings` + test + snaps green. ohmyrust audit:
1 pre-existing error (TRIVIAL_WAIVER_REASON
`src/pals_create.rs:417`, from r38), 88 warnings,
none from this lane. `CARGO_BUILD_JOBS=1` locally
(targeted test superseded by CI linux green under
VM contention, killed rather than queued).

## Left (named, not hidden)

- Same fixture gap remains in dock/palette/settings
  seeded scenes whose 6b5042c refs carry the section;
  those are their own lanes, not claimed here.
- Transcript behaviour owed list unchanged
  (transcript-r30: runtime-task/approval/thinking
  blocks, result cards, computer label rows).
- Not release-ready: unsigned, no device test.
