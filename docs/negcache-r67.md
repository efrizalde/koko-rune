# r67 negative cache + find keys

Lane `feat/r67-negcache` off `62cc69b`. Judge: v1
`44e1640..4dcaca7` (v0.5.7..v0.5.8), files
`packages/koko-client/src/negativeCache.ts` (+72/-26) +
`negativeCache.test.ts` + `tests/negative-cache.test.mjs`,
`apps/gpuix/src/dock/Explorer.tsx` search hunk (+11/-4 of
its +59/-15; the archive/preview hunks are the preview
lane's), `apps/gpuix/src/find/keys.ts` (+8) +
`find.test.ts`.

Verified first: Rune `src/` had no negative-cache
equivalent (grep: only unrelated "negative" words), so the
whole v1 module is ported, not just the delta. r66
chat-history find already landed (`2a7742d`); not redone.

## Ported

- `src/negative_cache.rs`: `NegativeCache` (60s bounded
  non-renewing window, 256 oldest-first, account isolation
  with generation so a late reply from a previous account
  neither refills nor clears, explicit bypass that does not
  disturb the entry, `record` answering whether it landed,
  `is_current`), `permanent_miss_kind_*` (404/410
  not-found, 403 permission; 401/408/429/5xx and
  offline/internal transient), `normalize_remote_path`
  (UNC/drive-relative spellings stay distinct),
  directory/media/git-status/branch keys, and
  `GitStatusMisses` (deleted-folder `missing` answer and
  denied read both remembered and handed back; transient
  answer from a current probe ends the remembered denial;
  explicit Refresh always asks). Tests mirror
  `negativeCache.test.ts` case for case plus the
  `negative-cache.test.mjs` denied-read case, the
  transient-explicit-ends-denial case, and
  late-reply-cannot-clear.
- Wiring (`src/daemon.rs`): the shared cache + git misses
  live in the serve loop (`Misses`), so the window survives
  reconnects; account scope is endpoint address + credential
  hash (v1 `activeEnvironment().id` has no Rune twin;
  re-pairing the same address under another account cannot
  inherit misses). `git.status` leg of Changes reads
  through `GitStatusMisses` (`GitRow.missing` now parsed);
  Explorer `files.list` records/serves directory misses
  with v1's remembered-error words ("Permission denied" /
  "No such directory"); a non-explicit `files.search` is
  skipped (`DockData::SearchSkipped`, painted results
  stand) while the root folder's miss is remembered.
- Explicit bypass (`src/dock.rs`, `src/dock_rpc.rs`):
  `DockFetch::{Changes,Tree,Search}` carry `explicit`;
  Retry is explicit, typed search is explicit (always
  asks), context switch / reconnect / turn-settle re-reads
  are not. `Refresh::Explicit` names the distinction.
- Find keys: verified, not re-ported. The output-viewer
  lane landed on main during this lane (`aa0c4ad`) with the
  same v1 semantics (`registerOutputFind`): while the
  viewer is open, Find claims its find bar and thread find
  stays closed; closing hands the chord back
  (`src/rest.rs` `find-in-thread`, `Viewer::claim_find`).
  A registry seam drafted here was deleted on merge rather
  than kept as a second source.

## Remaining / owed elsewhere

- No timed Explorer disk poll in Rune (v1 `DISK_POLL_MS`
  re-list + slower search tick): the search-skip wiring is
  in place for it, but nothing issues a non-explicit search
  yet. The poll itself is owed outside this lane.
- `branch_miss_key` ported + tested; its v1 consumer
  (composer `BranchNotice` branch read) does not exist in
  Rune yet. Dock `git.branches` (base picker) is not a v1
  negative-cache consumer and was left alone.
- Other delta consumers are other lanes' surfaces and were
  not wired: PdfPreview media misses, pulls
  Actions/Issues, mobile Files/BranchNotice/PrLinkCard
  (shared logic is here for them).
- Fetch keys scope device as `"local"`: dock fetches carry
  no machine/thread-root, so directory keys root at the
  project and git keys scope by thread (v1 keys also name
  machine and folder root). Same-folder misses still share
  one window per project/thread; a remote-machine thread
  and a local one cannot collide because thread/project ids
  differ.

No visual change; no parity frame moves. Behaviour only.
