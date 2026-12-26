# Pals create flow (r38 lane PALS CREATE)

Base: `origin/main` 28ce2f9 (r37 merged). v1 judge:
koko `6b5042c` v0.5.0. Recorded from v1 source
(`pals/CreatePal.tsx`, `pals/AvatarPicker.tsx`,
`pals/Field.tsx`, `pals/PalModelControl.tsx`,
`pals/learning/DescribePal.tsx`, `pals/store.ts`
createPal, client `pals.ts` palDraftProblems/
applyPalPreset/palCreateParams, `palLearning.ts`
applyGeneratedDraft/palCreateParamsWithDraft,
`pals.fixture.tsx` PRESETS) before porting.

## Ported (`src/pals_create.rs` + pals_ui wiring)

- New Pal press (header + / options menu) opens the
  680 dialog when connected; offline/seeded refuses
  named ("Not connected to kokod — a Pal was not
  created."), nothing faked. Escape / Cancel / X
  close (not while busy).
- Preset grid: daemon presets from `pals.list`
  (now folded into the shell) in 3 columns + inline
  "Describe yours" card; selecting fills only
  untouched fields (name/description/avatar/hue/
  soul), clears a picked image when avatar untouched.
- Describe with AI: prompt (4,000 counter), Write a
  draft / Write again via `pals.drafts.create`
  {description, name when touched}, preview (avatar,
  name, description, "How it talks:", starter
  skills), Use this draft fills untouched fields;
  Create sends `draft_id` and omits a soul still
  equal to the draft's (daemon recomposes).
- Model: required explicit pick, never the app
  default — inline list over the live catalog
  (available providers, ACP excluded, v1 rule),
  effort + account chips when the model/provider
  offers them; attempted-without-model shows
  "Choose a model for this Pal before creating it."
- Avatar: 56 preview disc, v1 24-emoji row, custom
  emoji field (first pictographic grapheme as
  typed), image upload via file picker
  (PNG/JPEG/WebP by extension, under 5 MB, v1
  refusals verbatim), hint line.
- Name / Self-introduction / Personality with v1
  placeholders, hints, counters (description when
  non-empty, personality always), validation
  verbatim: "Add a name", over-limit sentences with
  grouped counts (200 / 2,000 / 12,000, Unicode
  scalar count); problems show once touched or
  after a Create press; Create stays pressable.
- Create: `pals.create` via the r37 outbox with
  trimmed name/description, non-image avatar, hue,
  soul, capabilities all on + explicit model,
  draft_id when applied. Busy guard; refusal keeps
  dialog + fields with the daemon's line in the
  footer. Success folds the Pal into the shell,
  sets a picked image (`pals.avatar.set` with the
  create version; failure named in a notice, Pal
  still opens), then `pals.open` opens its
  canonical thread. Disconnect clears busy flags.
- Seeded scenes `pals-create` / `pals-create-dark`
  (fixture presets verbatim) for snaps; no v1
  reference frame for this dialog yet, no parity %
  claimed.

## Still owed (exact)

- Preset portrait bytes: v1 uploads the bundled
  portrait (non-Riri presets, avatar untouched)
  after create; portraits are not bundled yet, so
  the preset avatar travels in create instead.
- PNG centre-square crop before upload (v1
  `squarePng.ts`); picked images go as-is.
- Full model-picker popover (search, provider rail,
  traits/fast/qualifier meta, reload); this lane is
  an inline provider/model/effort/account list over
  the same catalog. Model trigger provider mark.
- Multi-computer create target ("New Pal on {name}",
  remote `pals.create`); creates on this computer.
- Avatar preview of a picked image's bytes (shows
  initial disc + "Image picked" until avatar bytes
  land); drag-drop onto the preview.
- Set-up/import/group/settings/detail surfaces
  (unchanged from docs/pals-r37.md owed list).
- Not release-ready: unsigned, no device test.

## Gate

fmt + clippy `--all-targets -D warnings` + unit
tests (validation/counters, preset+draft fill,
explicit model/capabilities, emoji/image refusals,
create settle/refusal/avatar-set-then-open).
