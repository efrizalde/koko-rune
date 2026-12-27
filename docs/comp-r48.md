# Composer r48 — queued-edit attachments + Save

Lane `feat/comp-r48`, base `origin/main`
`f28121a` (r47 merge). Judge: koko `7d6028d`,
read as text via `gh api` (`Composer.tsx`
`editQueuedItem`/`submit`/banner,
`composer/promptDraft.ts` `partsToDraft`).
Audit: quote-chip persistence landed r42, draft
text r45, queued-edit ref r46. Still owed from
that list: queued tray depth, read-image viewer,
declined variants, draft attachments per-thread.
Smallest complete slice picked: the queued-edit
entry/save gaps r46 named (attachment rows refused,
banner Save missing) plus the draft-overwrite
beside them.

## v1 record (7d6028d)

- `editQueuedItem`: already-editing guard, then
  `if (!empty && !stashCurrent()) return` — a draft
  in the way is stashed, never overwritten.
  `partsToDraft` seeds text + attachment chips
  (`seedAttachments`, borrowed), feedback
  "Editing queued follow-up: Enter saves it in
  place, Esc cancels".
- `partsToDraft`: text concatenates, file mentions
  return as `@path`, skills as `$name`, attachments
  dedupe by `asset_id` and seed borrowed; inline
  image/media become re-upload seeds; mention /
  thread / pull references rebuild from completion
  references; unknown parts drop.
- Submit while editing: `queue.update` over
  `buildParts()` (quote parts lead, attachments
  ride as parts), gated by `canSend` (non-empty,
  uploads settled); success clears the saved draft
  whole and announces "Queued follow-up updated".
  `/btw` aside never fires while editing.
- Banner: pencil + "Editing queued follow-up:
  Enter saves it in place", ghost Cancel, primary
  Save (`queued-edit-save`, `disabled={!canSend}`,
  submits like Enter).
- `stashCurrent` clears the queued-edit lock.

## Ported

- `features::queued_draft` replaces `queued_text`:
  text/file-mention/skill words, attachment seeds
  deduped by asset. `None` (refuse, draft
  untouched) for inline image/media and
  mention/thread/pull reference parts rune cannot
  round-trip yet — editing must not silently drop
  them on save. Unknown parts drop, as v1.
- One `edit_queued` entry for tray Edit and the
  edit-newest-queued chord (was duplicated in
  `main.rs`/`rest.rs`): guard, parse-before-stash
  (refusal leaves the draft in place; v1 parses
  after stashing because its parse cannot fail),
  stash-in-the-way, borrowed Ready chips seeded.
- Save in place builds parts like a normal send:
  quote chips lead the words, ready attachments
  ride as attachment parts, attachment-only edits
  save; an uploading/failed chip holds the save
  (v1 `canSend`). Success clears draft +
  attachments + this thread's quotes (chips used
  to linger and would resend) and announces
  "Queued follow-up updated". `/btw` no longer
  hijacks an edit.
- Banner gains the pencil and primary Save,
  disabled while `!can_send`, submitting through
  the same `send` path as Enter.
- `stash_current` clears the queued-edit lock
  (v1), so ⌘⇧S mid-edit ends the edit instead of
  leaving a lock over an empty composer.

## Left (named, not hidden)

- Inline image/media queued rows and
  mention/thread/pull reference parts still refuse
  editing (named in the tray error); v1 re-uploads
  / rebuilds them.
- Attachment label tokens (`@image1` etc.) are not
  modelled in rune chips, so a seeded chip's label
  word stays in the text as typed; save sends the
  chip as an unplaced attachment part, as v1 does
  for unmentioned attachments.
- Draft attachments still not per-thread/persisted;
  read-image viewer, declined variants, queued
  tray depth still owed.
- Seeded scenes unchanged by construction (banner
  paints only while editing; no seeded
  queued-editing scene); no parity number claimed.
  Not release-ready: unsigned, no device test.
- Gate honesty: `cargo fmt` clean; ohmyrust
  audit `--changed` 0 errors (16 pre-existing
  file-level warnings). Local
  `cargo test`/`cargo check` both died on
  "Disk quota exceeded" writing build outputs
  (shared target, then own target; 12-lane
  contention) before reaching this crate, and a
  retry after freeing the target did not finish
  in ~13min under the same contention — tests
  are in tree
  (`features::tests::queue_parse_preview_summary_and_steer_gate`
  extended, `main::tests::queued_edit_stashes_draft_seeds_attachments_and_saves_parts`)
  and the merge lane's CI fmt/clippy/test must
  gate this slice.
