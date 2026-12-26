# Pals group settings (r41 lane PALS GROUP SETTINGS)

Base: `origin/main` ef3c807. v1 judge: koko `6b5042c`
v0.5.0 (re-verified latest main at lane start).
Recorded from v1: `pals/GroupChat.tsx`
(`GroupSettingsSheet`/`GroupSettings`,
`GroupTitleActions`), `pals/conversations/
ConversationSettings.tsx`, `pals/CreateGroup.tsx`
(`MemberPicker`, `REPLY_MODES`), `pals/groups.ts`
(`openGroupSettings`, `updateGroup`, `askDeleteGroup`),
client constants (`PAL_GROUP_PROMPT_MAX_CHARS` 8000,
keep-talking max 3).

## Audit (before this lane)

The sheet did not exist: the group row menu Settings
and the chat title-actions Settings both settled as
"Group settings aren't in this build yet.", and title
Delete refused too although the delete confirm already
existed. The group fold dropped speaking_mode,
group_prompt, organizer, keep_talking,
auto_continue_plan, and member model overrides, so no
form could seed. `pals.groups.update` RPC params were
already complete in `pals_rpc.rs`.

## Landed

- Fold keeps speaking mode, group prompt, organizer,
  keep-talking, auto-continue, and each member's
  per-group model override (carried through a save
  untouched, v1 members pass whole).
- Inset 600 sheet (v1 `GroupSettings` +
  `ConversationSettings`), seeded on open, Save sends
  every field via `pals.groups.update` (organizer
  dropped when no longer a member): Name (problems
  paint immediately, v1), Pals picker 1-6 in pick
  order (standing/model kept for members already in),
  Answering switches, Who answers + First answers
  radios, Organizer select (No organizer + listed
  members; non-member reads No organizer), Keep
  talking / Run plan steps in a row toggles, Group
  instructions (counter, over-long blocks Save),
  Delete group… (confirm over the sheet), footer
  Saved / refusal line, sheet stays up after save,
  edits clear Saved. Save disabled on problems or an
  over-long prompt.
- Entry points: group row menu Settings
  (`openGroup(id, 'settings')`), chat title-actions
  Group settings… and Delete group… (both real now).
  Sheet closes when its group is deleted (settle or
  `pals.groups.changed`), paints nothing for a gone
  group, busy clears on disconnect.
- Seeded scenes `pals-group-settings` (+dark) and CI
  snaps. No v1 ref frame for the sheet exists in the
  parity set, so no parity % is claimed.

## Honest deltas / owed

- Organizer select cycles on press (kit Select
  precedent in this codebase); v1 opens a dropdown
  menu. Same values, different pick gesture.
- Refusal line is the daemon's raw line (local
  precedent); v1 wraps via `problemSentence`
  ("Couldn't save the group: …" shape).
- Group Details right-sidebar pane
  (`GroupDetailPane`, incl. its Edit group settings…
  button) still owed — detail-pane lane.
- Attachments upload + plan step editing in group
  chat still owed (unchanged).
- Not release-ready: unsigned, no device test.
