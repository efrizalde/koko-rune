# Find close deletes the session r60

Lane `feat/r60-find` off main `b0cec00`.
Pin/refs `52d4680`; find parity 95.6700
(second-worst). V1 judge `find/{store,FindBar,
keys,useFindJump}.ts(x)` + `kit/SearchField.tsx`
read as text at `52d4680`.

## Parity diff

Seeded find snaps from CI `52402485736` linux
`snaps` artifact (head `09c13d1`, shipped find
paint unchanged since) vs
`parity/r5/reference-52d4680/find-{light,dark}`:
Δ8/255 whole-frame 95.8447 light / 95.4964 dark
(mean 95.6706, the reported 95.6700). Eye-checked
side by side: bar geometry, fills, highlight row,
date row and buttons match; the bar region alone
(x800-1270, y40-190) measures 96.92/96.70 with
only 165/65 solid (>40) pixels, worst cells on
snippet/date text. Whole-frame residual is
transcript/sidebar text AA + shared chrome, as
r46/r59 measured — no structural paint lever in
find code. The one paint delta taken is hover
only (below), so seeded parity is unchanged by
construction.

## Audit (basics vs v1)

Verified against the v1 source, already matching:
open focuses + selects the query, re-press while
open only refocuses; Enter/⇧Enter and ⌘G/⇧⌘G
step (terminal/page keep the chord), Escape
closes from field, date fields and globally;
next/prev disable with no rows, wrap, page past
the loaded page and before a jump window;
first settle jumps forward from the reading row
and scrolls, already-in-view holds still (r58);
close restores the reader position unless a hand
scroll moved it; editing criteria blanks the rows
but holds the count (r59); invalid/reversed
dates fail as "Check the dates"; `file_find.rs`
matches `dock/fileFind.ts` case for case.

Broken basic found: close kept the whole
session. V1 `closeFind` deletes the session,
clears its debounce timer and request — the next
⌘F opens an empty bar. Ours retained query,
dates, held page, index and target across
close/reopen (and across the thread-switch
close), repainting stale results indefinitely
until a criteria edit, with the wash back on
reopen and no re-search. The code comment even
claimed the opposite of v1.

## Change

- `drop_find_session` (both close paths) now
  deletes the session: criteria fields and
  committed days, held page/key, index, offset,
  render cap, searched query, target, step/paging
  flags and the seen-criteria tuple clear; a
  queued find fetch is dropped unsent and an
  in-flight answer settles stale against the
  cleared key, as v1's request-id delete.
  Reader-position restore on close is unchanged
  (taken before the drop).
- Carried criteria on an open-bar thread change
  re-search immediately (v1 `openFind` searches
  at once), not after a fresh debounce:
  `find_at` resets so the next tick queues.
- Clear disc is v1 `SearchField`'s: hover ink
  0.12 → 0.2, and clearing is `onChange('')`
  only — focus returns to the field, a leftover
  date range re-searches with the wash standing
  until settle, instead of the old manual
  index/searched/target wipe.

## Tests / parity

- New unit `find_close_deletes_the_session_like_v1`:
  settled page + target, queued page dropped on
  close, criteria/page/target/mark gone, stale
  settle dropped, reopen empty and searching
  nothing. `find_closes_when_pane_thread_switches`
  updated to the v1 semantics.
- Seeded find scene seeds the open bar directly,
  so seeded parity is unchanged by construction;
  find stays 95.6700 vs `52d4680` unless merge
  re-measure says otherwise. No local build
  (memory-bound lane, sibling lanes building);
  `cargo fmt` on the changed file + ohmyrust
  audit --changed 0 errors (6 pre-existing
  warnings) locally, CI is the gate of record.

## Left (named, not hidden)

- Result-row keyboard focus (v1 `tabIndex` rows,
  Enter/Space select) still owed; the pals
  "Find in chat" menu item opens the bar without
  focusing the field (its closure has no `Tx`).
- In-view test still uses the highlight union
  rect where v1 uses its 24pt slice (r58);
  folded code-block expansion rides on v1's code
  fold, which the port does not paint.
- Not release-ready: unsigned, no device test.
