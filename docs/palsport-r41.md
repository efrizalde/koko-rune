# Pals preset portraits (r41 lane)

Base: `origin/main` ef3c807. v1 judge: koko
`6b5042c` v0.5.0 (also latest main at lane start),
`apps/gpuix/src/pals/PalAvatar.tsx` +
`AvatarPicker.tsx` + `CreatePal.tsx` +
`assets/pals/*` read at that rev. Closes the
"preset portraits not bundled" owed item named in
`docs/pals-ui-r36.md`, `docs/pals-create-r38.md`,
`docs/pals-detail-r39.md`, `docs/palsset-r40.md`
and the module headers.

## Landed

- **Bundled assets**: the five v1 portraits copied
  byte-identical into `assets/pals/` (riri.webp
  384×384, reviewer/researcher/writer/planner.jpg
  320×320, ~194 KB total) and embedded with
  `include_bytes!`, so the single exe carries them.
  `src/pals_portraits.rs` mirrors v1
  `PRESET_PORTRAITS` (ids + mimes), decoded once
  through Rune's `ImageCache` (jpeg/webp codecs at
  the pin) and painted cover-cropped
  (`pixels_fit(Fill)`, v1 `objectFit: cover`),
  clipped to the avatar radius, 1px rim white 0.10
  dark / black 0.08 light (v1 image branch).
- **Resolution** is v1 `presetPortraitPath`: a known
  preset avatar wins, else a known preset id, so
  emoji-backed presets (Reviewer/Researcher/Writing
  partner/Planner) paint their portrait in the
  create grid and picker preview before creation.
  Unknown preset ids keep the hue initial disc.
- **Rendering everywhere the shared avatar paints**:
  sidebar cards, group rows/cluster/messages, Pal
  chat hero/chip, desk strip, transfer summary,
  settings header + profile preview, detail pane
  rounded-square portrait (54/r13) and peer chips —
  one core (`pals_ui::avatar_core`/`avatar_sized`),
  detail's duplicate paint deleted. Ring geometry
  now follows all three v1 tiers (≥56: pad 3,
  stroke 2.5/1.5; ≥28: pad 2, stroke 2/1; else pad
  1.5, stroke 1.5) and the ring's outer radius
  follows the corner radius (detail idle ring was
  +4, now radius+pad+stroke).
- **Built-in fallback** (v1 `PalAvatar`): the
  built-in Pal with an uploaded-image avatar paints
  Riri's portrait instantly; `Avatar::Image` is now
  distinct from unknown kinds so only image avatars
  get the fallback (built-in emoji/unknown-preset
  paint as v1).
- **Picker** (create dialog, v1 `AvatarPicker`
  `presetId`): the 56px preview shows the selected
  preset's portrait until the avatar is touched
  (emoji/custom-emoji/image pick replaces it);
  preset cards show their 34px portraits.
  Settings profile preview/header paint the saved
  preset portrait (no presetId there in v1).
- **Create upload** (v1 `readPresetPortrait` +
  `create`): a picked image wins; else an untouched
  avatar with a selected non-Riri preset uploads
  the bundled portrait bytes via `pals.avatar.set`
  after `pals.create` (local and remote-computer
  branches alike, failure named, Pal still opens).
  Riri uploads nothing — its preset avatar travels
  in create and the daemon portrait paints.

## Still owed (exact)

- Uploaded-avatar bytes (`pals.avatar.get`) in every
  avatar paint + picked-image preview bytes in the
  create/settings pickers + drag-drop onto the
  preview; PNG centre-square crop before upload.
- Pals onboarding flow itself (not built in rune;
  when it lands, its preset choices paint via the
  same `portrait_id` and its create uploads the
  non-Riri portrait, v1 `Onboarding.tsx`).
- Settings AvatarPicker proper (emoji row + upload
  in one picker, 56px preview) — profile page still
  splits hue swatches / emoji field / picture field;
  the portrait itself now paints in both previews.

## Gates

- New tests: portrait table ids/mimes/magic bytes,
  every portrait decodes square ≥320, v1 resolution
  precedence, `read_preset_portrait` byte
  round-trip, create-upload rule (non-Riri / Riri /
  touched / picked-wins / none).
- Full bin suite 523/523, `cargo fmt --check`
  clean, `cargo clippy --all-targets -D warnings`
  clean. `ohmyrust audit --changed`: 1 error + 12
  warnings, all pre-existing whole-file findings in
  touched files (large-file/clone density, one old
  waiver reason in `pals_create.rs`); none in
  `pals_portraits.rs`.
- Snap proof by eye: seeded `pals` (cards + group
  cluster), `pals-create` (all five preset cards),
  `pal-detail` (rounded-square + hero/chip),
  `pal-settings` (header + profile preview) paint
  the portraits cover-cropped with rings/rim.
  Parity % vs 6b5042c refs is the measure lane's
  number, not claimed here.
