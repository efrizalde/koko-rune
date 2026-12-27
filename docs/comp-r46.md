# Composer r46 — queued-edit ref persistence

Lane `feat/comp-r46`, base `origin/main`
`09a1116` (r45 merge). Judge: koko `7d6028d`
(re-verified latest main at dispatch), read as
text via `gh api` (`composer/queuedEdit.ts`,
`composer/drafts.ts`, `Composer.tsx` queued-edit
paths). Audit source: r45 comp owed list.
Re-verified at `09a1116`: draft text persisted
(r45) but the queued-edit ref did not — rune
kept only the row id in memory, so a restart
(or leaving and returning) turned an in-place
queued edit into an ordinary draft that would
send twice, the exact failure v1 #1153 guards.
Picked over draft attachments (rune attachments
are still one global list, not per-thread — a
bigger slice) and group/project draft keys (no
project-scoped composer yet).

## v1 record (7d6028d)

- `QueuedEditRef { id, fingerprint }` rides the
  stored draft (`StoredDraft.queuedEdit`);
  fingerprint is cyrb53 over the row parts'
  JSON as they stood when editing began.
- Restore: banner + save-in-place return before
  the queue loads; once rows arrive,
  `queuedEditState` settles attached / gone /
  changed. Gone: "That follow-up left the
  queue, your text stays here as a draft".
  Changed: "That follow-up changed elsewhere,
  your text stays here as a draft".
- Edit again on the same row: "Already editing
  this follow-up: Enter saves it in place, Esc
  cancels", never reloads the queued copy over
  the saved text. Starting an edit announces
  "Editing queued follow-up: Enter saves it in
  place, Esc cancels".
- Cancel (Esc or banner button): lock clears,
  "Edit cancelled, the text stays as a draft".
- Clearing the draft whole forgets the edit:
  "Queued edit cleared, the follow-up is
  unchanged"; the ref alone never keeps a draft
  (`keep` forgets when every part is empty).
- Banner: "Editing queued follow-up: Enter
  saves it in place" + Cancel + Save.

## Ported

- `src/drafts.rs`: `QueuedEditRef`,
  `fingerprint_message` (cyrb53 over parts JSON,
  UTF-16 units like JS `charCodeAt`),
  `queued_edit_ref`, `queued_edit_for`;
  `StoredDraft.queued_edit` persisted as v1's
  `queuedEdit {id, fingerprint}` in
  `composer-drafts.json`; malformed refs parse
  away without losing the text; `keep` takes
  the ref and still forgets on empty text.
- `features.queued_editing` is now the ref, set
  with fingerprint at both edit entries (tray
  Edit button, edit-newest-queued chord), each
  with v1's already-editing guard + feedback.
- Sync (`sync_stored_drafts`): the live
  thread's draft carries the lock to disk;
  non-live threads and Pals preserve their
  stored ref, so leaving/returning and restart
  restore the edit; clearing the live draft
  whole clears lock + stored ref with v1's
  line.
- Restore: when the queue thread switches, the
  stored ref for that thread re-arms the lock
  before `queue.list` settles.
- Validation: `queue.list` settle compares the
  row fingerprint (v1 `queuedEditState`):
  gone/changed clears the lock and announces
  v1's line, text stays as an ordinary draft;
  attached stays silent. The next draft sync
  erases the dead ref from disk.
- Banner label matches v1; Cancel and plain
  Escape (home composer only) keep the words
  as a draft with v1's line — rune previously
  discarded the text on Cancel and had no Esc.

## Left (named, not hidden)

- Draft attachments still not persisted and not
  per-thread (one global chip list leaks across
  threads); group/project/coordinator draft
  keys still owed (no project composer).
- Banner Save button (v1 primary) not added:
  Enter already saves in place; adding the
  button is chrome, named here rather than
  silently skipped.
- Editing a queued row with attachments still
  refused as text-only (pre-existing rune
  limit, v1 `partsToDraft` seeds attachments).
- Seeded scenes unchanged by construction (no
  seeded queued-editing state; banner label
  only paints while editing); no parity number
  claimed. Not release-ready: unsigned, no
  device test.
- Gate honesty: `cargo fmt` clean; targeted
  `cargo test queued_edit` did not finish
  locally (VM restart mid-build, then 12-lane
  contention/memory starvation on the cold
  target, killed after ~27min still compiling
  deps) — tests are in tree
  (`drafts::tests::queued_edit_ref_rides_the_draft_and_dies_with_it`,
  `queued_edit_ref_syncs_restores_and_clears_with_draft`,
  `features::tests::remembered_queued_edit_settles_gone_changed_attached`)
  and the merge lane's CI fmt/clippy/test must
  gate this slice. No ohmyrust binary on PATH.
