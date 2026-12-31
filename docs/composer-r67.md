# Composer r67: queued-edit hold + edit pasted text

Judge: koko `4dcaca7` (v0.5.8), delta from `44e1640`
(v0.5.7). Commits: `ff7cd7a` fix(composer) hold a
queued follow-up while it is edited, `8897ed6`
fix(composer) read the changed row parts from its
message, `feac857` feat(chat) edit pasted text
(composer half). The r66 single-row started-chat
composer is untouched (a queued edit still keeps
the footer, attachments still keep it).

## Queued-edit hold (ported)

`src/queued_edit_hold.rs` is v1
`composer/queuedEditHold.ts` + `PendingQueueUnlocks`
as a clock-injected state machine: v1 injects
promise calls and timers, Rune's calls ride the
features outbox and settle through `apply`, so
methods return actions and settles come back
explicitly. Rules case-for-case: acquire/re-acquire
renews the same session at once, renew every
120s against the 600s daemon lease, failed lock
retries every 15s while the hold stays wanted,
giving up cancels the retry, release during a
landing lock unlocks on confirm, a failed unlock
is resent unlock-only, a row changed elsewhere
ends the hold, archiving releases only that
thread's holds. Tests mirror all eight
`queuedEditHold.test.ts` cases.

Wiring (v1 `Composer.tsx` + `composer/store.ts`):

- Fresh Edit confirms `queue.edit_lock` first
  (feature `queue.edit_lock.v1` from daemon.info);
  no edit opens unheld. A failed hold names the
  refusal, cancels the retry, and re-reads the
  tray. An older daemon without the feature opens
  unlocked, as before. A second Edit press while
  the hold lands is a no-op.
- Words typed while the hold lands are a newer
  draft: the hold releases and the edit waits for
  another click ("Draft changed, edit the
  follow-up again"). Leaving the thread before it
  lands releases it instead of wedging the queue.
- A remembered edit restored after a restart or
  remount re-acquires in the background and keeps
  retrying; the queue-list validation still
  converts a gone/changed row to a draft. Poll
  re-acquires only on thread/edit change (v1
  effect deps), so a hold released by a row change
  is not silently re-taken.
- Ending the edit releases, however it ends: save,
  Cancel button, Esc, stash, draft cleared whole,
  row gone/changed at queue-list settle. Thread
  switches do not release (the hold map outlives
  the composer slot).
- Thread events release: `message_removed`,
  `message_queue_merged` (merged_id), `turn_started`
  (message_id), `message_queue_updated` compares
  the fingerprint of `event.message.message.parts`
  (parts live one level down, `8897ed6`),
  `thread_archived` releases the thread's holds.
- Banner copy from `feac857`: "Editing queued
  follow-up · Enter to save".

## Edit pasted text (ported, composer half)

`src/pasted_text.rs` ports the pure rules:
`editableAttachmentText` (full bytes, no NUL,
UTF-8 with BOM kept — it lives in v1
`attached.ts`, another lane's file this round, so
the rule is ported here verbatim), `formatBytes`,
paste-notice meta (`{lines} lines · {bytes}`),
one-line preview, editor footer meta, save
validation, save gate. Tests mirror the v1
`attached.test.ts` editable-text case byte for
byte.

Surface: a pasted-text chip shows its lines/bytes
meta and an Edit pencil (v1 `paste-edit`); dropped
text files whose bytes are local get the same
edit-copy affordance. The editor dialog (760 wide,
pencil + name header, mono field, footer meta,
Cancel/Save) edits a draft copy: Save validates
(chip unchanged, no duplicate text, budget),
uploads a new asset under the same name/media
type, and only then swaps the chip in place —
same position and name, no longer borrowed, so a
borrowed upload or the file on disk never changes.
Cancelling leaves the last save intact; closing
dirty asks Discard/Keep editing; a failed save
keeps the editor open with the refusal named and
the chip untouched. Reopening shows the saved
text. This matches the `text-preview.verify.ts`
paste flow (edit, save, reopen, cancel keeps).

## Blocked / remaining (exact)

- No `AttachmentTextPreview` read-only preview in
  Rune at all (pre-existing): sent-message text
  chips, binary/truncated notes, copy, expand,
  and "Edit as draft" from a sent attachment
  (transcript surface) are not built here. The
  editor opens only from a draft chip whose bytes
  are local; restored/borrowed chips have no local
  bytes and Rune has no `assetBytes` fetch, so
  they stay uneditable until that fetch exists.
- No paste-notice system in Rune (pre-existing):
  a large paste attaches directly, with no
  Paste inline / Keep file choice and no spoken
  announcer. The delta's notice meta + Edit are
  on the chip instead; the notice itself is owed
  with the large-paste surface.
- `BranchNotice.tsx` delta (denied branch read
  remembered for the miss window via
  `sharedNegativeCache`) has no Rune surface: there
  is no branch-mismatch notice to attach it to.
  Owed with that surface, not faked here.
- AttachmentStrip/attached.ts deltas (chip card
  restyle, `attachmentView` title rule) are the
  attach lane's; untouched. Edited files keep
  their original name here because the chip name
  never changes.
- Window-close `releaseAll` has no Rune exit hook
  wired; the 600s daemon lease is the backstop,
  as in v1 when the process cannot finish.
- Remote-machine threads: holds ride the local
  features outbox like every other queue call;
  v1 routes per-thread RPC to the owning machine.
  Same limit as the existing queue calls.
- Parity vs `4dcaca7` refs not measured in this
  lane; no parity number claimed. Local cargo not
  run (memory); CI is the compile/test gate.
