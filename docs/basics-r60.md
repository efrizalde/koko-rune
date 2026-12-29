# r60 basics: persistence audit + fix

Base `b0cec00` (origin/main), v1 pin `52d4680`.
Audit of usable persistence basics vs v1; the top
real gap is fixed in this lane, the rest are named
owed with owners. No release-ready claim: Grope's
device/scroll retest is still pending.

| Basic | v1 | koko-rune before r60 | Verdict |
| --- | --- | --- | --- |
| Composer draft text across thread switch | `composer/drafts.ts` keep/get per key | Text swaps in `select_thread_inner` / `enter_new_chat` / `leave_new_chat`; test `free_and_thread_drafts_swap_and_sync_to_store` | Done |
| Composer draft text across restart | Draft store persisted in shell persist | `composer-drafts.json` in own KokoRune root, loaded live in `setup`, synced+written each poll (`persist_drafts`), corrupt file preserved/blocked; `src/drafts.rs` tests | Done |
| Draft attachments across switch + restart | `StoredDraft.attachments`; a draft is kept while text, attachments or quotes are non-empty | **Gap**: chips were one global vec — they leaked into the arriving thread's composer on switch and were lost on restart; an attachment-only draft was forgotten (`keep` required text). `src/drafts.rs` header admitted "attachments are not ported yet" | **Fixed r60** (below) |
| Queued messages survive restart | Queue lives daemon-side; composer tray re-lists (`queue.list`), queued-edit ref rides the draft | `queue.add`/`queue.list` over kokod (bundled daemon keeps its own data dir), tray re-lists on thread open (`Call::QueueList`), queued-edit ref + fingerprint persisted in the draft and restored; tests in `features.rs`/`main.rs` | Done (daemon-owned; device retest owed) |
| Last-open thread restore | Shell persist restores the open surface | `open_thread` starts empty, selection defaults; nothing persists the last-open thread id | **Owed** — needs `main.rs` setup/selection wiring (shared file, merge lane) + a small prefs key beside `sidebar-prefs.json` |
| Sidebar state restore | `projectOrder`, `filter`, `activityCollapsed`, sidebar/dock width in shell persist | Order/filter/activity-collapsed/worktree folds persist (`sidebar-prefs.json`, `projects.rs` load/persist, poll-written); sidebar/dock width has no resizable state to persist yet | Mostly done; width owed with the resize surface (projects/dock lanes) |
| Window size/position restore | Desktop window bounds restored by the shell | Fixed `AppSpec::new("Koko Rune", (1280, 820), …)`; no bounds read/write, Rune `AppSpec` exposes size/min_size only in the pinned rev | **Owed** — needs Rune window-bounds API (position + resize events) before app-side persist is possible; do not fake it |

## Fix landed (draft attachments)

- `src/drafts.rs`: `StoredDraft.attachments`
  (stash chip shape, shared JSON via
  `stash::attachment_json`/`parse_attachment`);
  `keep` holds a draft while text **or**
  attachments are non-empty (v1 `keep`);
  `attachments_for` accessor; persisted rows carry
  `attachments` only when non-empty, malformed
  chips drop alone, attachment-only rows parse back.
- `src/main.rs` (composer sections only): chips
  park per draft key on switch/new-chat/Pal-leave
  (`stash_draft_attachments`, exact chips incl.
  upload state in-session) and restore on arrival
  (`load_draft_attachments`, persisted chips after
  restart; uploading/failed ride name-only and
  restore as failed, never faked ready — stash
  precedent). `sync_stored_drafts` writes the live
  composer's chips under its key and preserves
  stored chips for non-live keys.
- Tests: `attachment_only_draft_is_kept_and_round_trips`
  (drafts) and
  `draft_attachments_swap_with_thread_and_survive_sync`
  (main: no leak into arriving thread/free draft,
  attachment-only sync, restart-shape reload).

Known edges, named: Pal-chat arrival still restores
text only (pals lane owns that surface; leaving a
Pal parks its chips under its thread key, and the
stored copy persists); a composer with no thread id
yet drops chips on entering new chat rather than
leaking them into the free draft.

## Owed, in order

1. Last-open thread/surface restore (merge-lane
   `main.rs` wiring).
2. Window bounds restore (blocked on Rune API).
3. Sidebar/dock width persist (with resize state).
4. Device proof: draft/queue/window basics on
   Grope's Windows build; scroll retest pending.
