# Pals onboarding (r48 lane PALS behavior)

Base: `origin/main` f28121a. v1 judge: koko
`7d6028d`. Recorded from v1 as text:
`apps/gpuix/src/pals/Onboarding.tsx` (335 lines).

## Audit (what was actually left)

Port-map Pals rows r36–r47: chat apps + channels
subscription (r46), preset portraits (r41),
uploaded avatars (r42), group settings sheet
(r41), Group Details pane (r47), banner / What's
new host (r41) all landed — the named candidates
were already done. Still owed: drag reorder of
Pal cards, Pals onboarding flow, memory
feed/popover depth. This lane takes onboarding:
"Set up Pals…" in the Pals section options was
the last named refusal
(`Intent::SetUpPals` → "Setting up Pals isn't in
this build yet.").

## Landed

- `src/pals_onboarding.rs`: the 800 dialog (v1
  `PalOnboardingDialog`/`PalOnboardingView`),
  step pills, v1 testIds throughout
  (`pal-onboarding`, `onboarding-pal-{id}` /
  `onboarding-preset-{id}`, `onboarding-name-input`,
  `onboarding-custom-pal`, `onboarding-skip`,
  `onboarding-continue`, `onboarding-back`,
  `onboarding-model-picker`,
  `onboarding-about-input`, `onboarding-finish`,
  `onboarding-connect-apps`).
- Step 1 "Meet your Pal": up to three starter
  cards (existing Pals first, then presets whose
  name no Pal carries; built-in / Your Pal /
  Starter preset subtitles, 56 ringed avatar,
  description), Pal name field, Create custom Pal
  (dismisses, opens the New Pal dialog on the
  selected computer). Picking a card reseeds the
  form exactly like v1 `pickChoice` (a preset pick
  keeps typed About-you text).
- Step 2 "Model & setup": Model card (explicit
  model required; the create dialog's picker
  generalized as `ModelTarget`, same catalog /
  effort / account chips, error clears on pick),
  About you (3–6 rows), Memory & capabilities
  card (Memory/Tasks/Automations/Own skills
  switches, v1 copy), chat-apps finish row.
- Finish is real wire, no faking: no explicit
  model paints v1's "Choose a model for {name}
  before finishing." and sends nothing; an
  existing Pal saves via `pals.update`
  (`expected_version`, name, user_context,
  capabilities merged over its own); a preset
  creates via `pals.create` (description/avatar/
  hue/soul/user_context/capabilities) and uploads
  its bundled portrait via `pals.avatar.set`
  before opening (non-Riri, v1
  `readPresetPortrait`; failure named, Pal still
  opens). Refusals keep the dialog and fields
  with the daemon's line. Then `pals.open`; the
  "Set up chat apps" finish lands in the settings
  drawer on Chat apps with its channels read
  queued (v1 `openPal` then
  `openPalSettings(id, 'chat-apps')`).
- Dismiss (Skip / Escape / custom-Pal jump) and
  finish record the done flag live-only
  (`pals-onboarding.json` in the app root; v1
  localStorage `koko.pals.onboarding.done`).
  Offline, "Set up Pals…" refuses named. v1 never
  auto-opens onboarding (its first-open effect is
  a no-op comment), so neither does this.
- Seeded `pals-onboarding{,-dark}` +
  `pals-onboarding-setup{,-dark}` scenes and CI
  snaps. No v1 ref frame for the dialog exists
  in the parity set, so no parity % is claimed.

## Honest deltas / owed

- Card/dialog paint is the local settings-card
  token, not v1's glass `settingsCardStyle` +
  `GlassEdge` (same delta as the Pal settings
  cards); the model picker is the inline catalog
  list, not v1's anchored `PalModelControl`
  popover (same delta as create).
- Busy finish dims instead of v1's spinner;
  Skip/Back/custom-Pal wait while a finish save
  is in flight (create-dialog precedent; v1
  dismisses mid-save). Refusal lines are the
  daemon's words, not v1 `problemSentence` wrap.
- Starter cards press on click; v1 also takes
  Enter/Space when focused (no focus model for
  cards here yet, hero-chip precedent).
- Drag reorder and memory feed/popover still
  owed (unchanged).
- Not release-ready: unsigned, no device test.

## Gates

fmt clean local; ohmyrust audit 0 errors / 100
warnings (base 99; the +1 is clone-density on
the new file). Local check/test memory-starved
under the swarm, CI is the gate stated plainly:
linux success at `14e59f4` (run 52054671099,
fmt/clippy `-D warnings`/test/snaps) after three
recorded fix rounds (compile, clippy, moved
clone). Seeded onboarding snaps eye-checked
light+dark, both steps (starter cards, pills,
model card, switches all paint clean); the
eye-check caught preset cards painting emoji
instead of bundled portraits, fixed in
`fa8b113`, whose CI was still queued behind the
swarm at report. Windows job in progress at
report.
