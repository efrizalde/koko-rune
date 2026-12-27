# Pals AvatarPicker preview/disc/drop + settings Profile shape (r53 lane PALS)

Base: `origin/main` 4ac3d56. v1 judge: koko
`7d6028d` (re-verified latest main this lane,
v0.5.1 = pin/refs/bundled, no chase owed).
Recorded from v1 as text:
`apps/gpuix/src/pals/AvatarPicker.tsx`,
`CreatePal.tsx`, `PalSettings.tsx` Profile.

## Audit (what was actually left)

behaviors-left §1 is stale: preset portraits +
avatar decode (r41/r42), drag reorder (r49),
group plan step edit, memory popover keys (r51),
onboarding (r48), multi-computer create target
(`create_machine`/`queue_on`) all landed. Real
remainder in the picker: a picked image painted
the hue initial + "Image picked" (no preview
bytes), the preview disc neither pressed nor
took a file drop, settings Profile had diverged
from v1 entirely (hue swatches + emoji textbox +
Picture field instead of AvatarPicker), and the
create title never named the target computer.

## Landed

- `PickedImage.preview` (v1 `PickedImage.preview`):
  `read_avatar_image` decodes the picked bytes
  (`pals_portraits::decode_pixels`, shared with
  preset/uploaded decode); the create picker disc
  paints them cover-cropped. Undecodable bytes
  keep the hue initial.
- One shared `avatar_picker` (v1 `AvatarPicker`)
  for Create (`create-pal-avatar`) and settings
  Profile (`pal-settings-avatar`): 56 preview
  disc presses to upload and takes a file drop
  (first path, same read rules), PAL_EMOJI grid
  (radio roles), another-emoji field picking as
  typed, Upload/Replace button, refusal or the
  type/size hint. Busy (settings upload) dims the
  button and drops disc press/drop (v1 `choose`
  guard).
- Settings Profile is the picker again: hue
  swatches / emoji textbox / Picture field
  deleted. A picked picture is held
  (`avatar_picked`, v1 `picked`) and previews over
  the saved avatar while `pals.avatar.set` flies,
  with v1's "Uploading the picture…" line; an
  emoji pick or a refusal clears it (v1
  `setPicked(null)`), refusal still names itself
  under the picker (v1 toasts it — delta kept).
- Create title names the target computer ("New
  Pal on {name}", v1 CreatePal header) when
  creating on a selected remote.
- Seeded `pal-settings{,-dark}` Profile paint
  changes toward v1 (picker shape); no v1 ref
  frame for either surface in the parity set, so
  no parity % is claimed.

## Honest deltas / owed

- Create/settings/onboarding full model-picker
  popover (inline provider/model/effort/account
  rows over the same catalog), chat-apps busy
  spinner + `problemSentence` refusal copy +
  NumberField arrows/Escape, memory scope
  popover outside-click/focus return, group-detail
  and desk/receipts keys.
- Avatar refusal is a picker line, not v1's toast
  (settings) — unchanged shape, named.
- Not release-ready: unsigned, no device test.

## Gates

Unit: picked PNG preview decodes 2x2, settings
picked held then cleared on refusal, create
title names Studio. fmt/clippy/test/ohmyrust
results in lane report / CI.
