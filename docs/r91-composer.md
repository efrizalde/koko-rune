# Composer r91: restored chips keep their file identity

Judge: koko `4dcaca7` (v0.5.8). Evidence: v1
`apps/gpuix/src/composer/stash.ts`
`StashedAttachment` carries `path: string`, and
its header notes the drafts store persists the
same shape; `attached.ts` `newFiles` dedupes a
pick against every attached chip's `path`.
Re-verified on current main (`649dfe0`, r90
landed): Rune's chip keeps its picked path in
session, but `StashedAttachment` had no path, so
a chip restored from the stash or the persisted
draft (restart) lost its identity and picking
the same file again made a second chip and a
second upload — the exact remaining item r90
named. No seeded frame restores a chip then
re-picks its file, so parity frames bound the
surface, not this slice.

## Port

- `src/stash.rs`: `StashedAttachment.path`
  (`Option<String>`; `None` on a paste, whose
  identity stays the hash, a borrowed chip, or a
  row saved before the path rode along), written
  only when set and read back filtering empty,
  like `hash`. The stash save/load round-trip
  test carries a path; the drafts round-trip
  chip does too (shared shape).
- `src/main.rs`: `stored_attachments` stores the
  chip's picked path when it spells as text;
  `restore_stash` and `load_draft_attachments`
  put it back on the chip, so `attach_paths`
  dedupe names a re-pick after either restore.
  A failed restored chip still retries (r90
  rule, unchanged).

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers), `@pastedN` inline token chip,
  sent-message preview "Edit as draft", the
  remote-machine relay leg, rapid-press
  `effortPending`, picker refusals, and the
  new-chat background start: unchanged from r90.
- A picked path that does not spell as UTF-8
  text is not persisted, so its restored chip
  does not dedupe a re-pick; v1 paths are
  strings throughout.
