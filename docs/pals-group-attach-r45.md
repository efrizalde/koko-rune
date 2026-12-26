# Pals group composer attachments (r45)

Judge: koko v1 `7d6028d` (0.5.1). Sources read:
`apps/gpuix/src/pals/GroupChat.tsx` (`GroupComposer`
attach/send), `pals/conversations/Attachments.tsx`
(chips), `pals/conversations/actions.ts`
(`uploadGroupFiles`), `composer/store.ts`
(`uploadPath`/`uploadBytes`), and
`packages/koko-client/src/palGroupConversations.ts`
+ its test (`attachmentProblem`, `fileSize`,
`addAttachments`) with `types.ts`
(`PAL_GROUP_ATTACHMENTS_MAX` = 20). Verified owed
at base `cf8b560`: the paperclip settled as the
named refusal "Attaching files to a group isn't in
this build yet." and `send_group` always sent
`attachments: []`, though `pals.groups.send`
already carried the field.

## Landed

- Paperclip press queues `Intent::AttachGroupFiles`;
  poll shows the file picker (prompt "Attach", v1)
  and uploads the picks one at a time in pick order
  through the existing `POST /assets` seam
  (`Command::Upload`, name + extension media type,
  25 MB cap). The batch lands as chips only when
  every upload did — v1 throws out of
  `uploadGroupFiles`, so a refusal (read failure,
  cap, no daemon, upload refusal) adds none of the
  batch, keeps held chips, and names the composer
  error line. While uploading the line says
  "Attaching…" and attach/send/Split work wait
  (v1 `uploading`).
- Chips are v1 `ComposerAttachments`/`Chip`: wrapping
  row above the composer card, 26 high, radius 8,
  wash 0.06, paperclip 13, name 12 truncated, size
  detail 11 (`fileSize`: "820 B" / "14 KB" /
  "3.2 MB"), max width 260, remove button labelled
  "Remove {name}" dropping by asset id. Uploads join
  once each by asset (`addAttachments`).
- Send carries the chips in `pals.groups.send`
  `attachments`; text may be empty when files are
  attached, Split work still needs words. Over 20
  files blocks send + Split work with v1's line
  "Attach up to 20 files to one message" (status
  line priority error > over-limit > too-many >
  Attaching…, v1). A send refusal keeps draft +
  chips; success clears both.
- Message attachments paint as the same chips
  (wrapping, size detail) under the user bubble
  (v1 `MessageAttachments`), replacing the bordered
  name-only rows.

## Tests

- `pals_group_chat::attachment_helpers_match_v1`:
  v1's own `attachmentProblem`/`fileSize`/
  `addAttachments` values.
- `pals_ui::group_attach_chips_send_and_settle`:
  refused batch adds none, dedupe, remove, files-only
  send params, Split-work refusal, refusal keeps /
  success clears chips, over-20 and uploading block.
- `main::group_attach_uploads_in_order_and_settles_whole`:
  no-daemon refusal, sequential uploads in pick
  order through a fake client, chips only when the
  batch is whole, refused upload keeps held chips.

## Still owed (named, not faked)

- The group detail pane (`pals_group_chat.rs`
  header), paste/drop attach into the group
  composer (v1 has neither there — picker only),
  and image-thumbnail chips (v1 chips are
  name + size for every file, images included).
