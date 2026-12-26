# Composer r45 — draft text persistence across restarts

Lane `feat/comp-r45`, base `origin/main` `cf8b560`
(r44 merge). Judge: koko `7d6028d`, read as text
via `gh api` (`apps/gpuix/src/composer/drafts.ts`).
Audit source: behaviors-left §4 + behavB-r42
"draft text/attachments persistence" still owed.
Re-verified at `cf8b560`: quote chips persisted
(r42) and per-thread drafts swapped in memory,
but draft text itself died with the process, and
the new-chat draft leaked into whichever thread
was opened next (one shared `State::draft`, no
free-draft stash). Picked over queue-tray
sections / declined-question variants / local
clock: losing typed text on restart is the
basic-usability gap.

## v1 record (7d6028d)

- `StoredDraft { text, attachments, quotes?,
  queuedEdit? }` by draft key; `keep` stores a
  non-empty draft, forgets the key when every
  part is empty; the store writes the newest
  `LIMIT = 100` entries (`slice(-LIMIT)`).
- A thread draft marks its thread, the free
  draft marks New chat (`sidebarDraftKeys`);
  a restart restores drafts in place.

## Ported

- `src/drafts.rs`: keyed store (`thread:<id>`,
  `free`), `keep` forget-on-empty + newest-100
  cap with recency, malformed-row-tolerant
  parse (repeated key keeps last), corrupt file
  moved aside dated / saves blocked when it
  cannot move (stash/quotes pattern), temp +
  rename writes to own-KokoRune
  `composer-drafts.json`. Live-only; seeded
  scenes never read or write it.
- Wiring (`src/main.rs`): stored drafts load at
  live startup; every poll syncs the store from
  the live / per-thread / Pal / free drafts
  (visited keys update or forget, unlisted
  threads' keys survive) and writes only on
  change, naming a failed write once. A held
  secret never reaches disk (persist waits out
  the catcher queue; leaving with a held key
  drops the text, as before).
- Restore: thread rows pick up their stored
  draft when lists land (live thread excluded,
  so a cleared draft cannot resurrect), the
  selected thread's restored draft enters the
  composer on first lists, a Pal's stored draft
  is offered back once when first seen, and the
  free draft restores into new chat.
- `enter_new_chat` swaps drafts at every live
  entry (sidebar row, Activity button, palette
  New chat, prompt link, onboarding finish):
  leaving thread/Pal keeps its text, free draft
  returns; leaving new chat stashes the free
  draft instead of leaking it into the thread.

## Left (named, not hidden)

- Attachments and the queued-edit ref v1 stores
  beside draft text are not persisted (rune
  attachments are not per-thread yet); quote
  chips already persist separately (r42).
- Group-chat draft, project/coordinator draft
  keys (no project-scoped composer yet).
- Seeded scenes unchanged by construction; no
  parity number claimed. Not release-ready:
  unsigned, no device test.
- Gate honesty: `cargo fmt` clean; targeted
  `cargo test -- draft` did not finish locally
  (VM restart mid-build, then 12-lane contention
  starved the cold target) — tests are in tree
  (`drafts::tests` keep/cap/parse/corrupt,
  `free_and_thread_drafts_swap_and_sync_to_store`)
  and the merge lane's CI fmt/clippy/test must
  gate this slice.
