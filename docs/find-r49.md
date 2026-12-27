# Find thread-switch close r49

Lane `feat/find-r49` off origin/main `53e4a79`
(r48 merged: 96.4069% mean vs koko `7d6028d`,
find 95.5400). koko pin `7d6028d`; v1 judge read
as text at that pin: `find/{store,useFindJump}.ts(x)`.

## Audit first

Find panel geometry/inks were measured exact in
r46 and unchanged through r48 (95.71/95.37
light/dark, residual glyph AA + shared chrome
outside the panel) — no structural paint lever
left in find code, so this lane takes the owed
behaviour r48 named: "a thread switch while the
bar is open keeps the bar open on the new thread
where v1 closes it".

Verified in v1 source at the pin, not from the
r48 note alone: `useFindJump.ts` — "The bar on
another thread than the pane's closes"
(`sessionThread !== threadId && !pane.frozen` →
`closeFind`). Rune did the opposite: `Rest::tick`
saw the pane thread differ from `find_thread`
and called `open_find(new_thread)`, following the
reader and re-searching the kept criteria there.

## Change

- `rest::tick`: pane thread ≠ find thread now
  drops the session (`drop_find_session`: bar
  closed, paging/jump/reveal/restore/moved
  cleared, no reader-position restore — that
  transcript is gone) and reports a view change.
  Criteria stay in the fields, as on `close_find`,
  so ⌘F on the new thread re-searches them
  (`open_find` thread-switch branch, unchanged).
- `close_find` shares `drop_find_session` after
  taking the restore position; behaviour identical.
- Test `find_closes_when_pane_thread_switches`:
  switch closes + signals + queues no re-search,
  criteria kept, same-thread tick leaves bar open.
- Seeded find scene untouched (seeding sets the
  session directly; tick thread matches), so
  seeded paint is unchanged by construction.

Named deviation kept: v1 `closeFind` deletes the
session, so criteria do not survive a close there;
ours keep them in the fields (pre-existing, r42).
v1's `pane.frozen` exception (frozen split pane
keeps its session) has no counterpart here — one
find session, pane thread is `current_thread_id`.

## Measured

Behaviour slice; no paint gain claimed. Find
stays 95.5400 vs `reference-7d6028d` by
construction (seeded scene untouched); merge
re-measure is the check. CI 52070504548 linux
green at `f87106b` (fmt + clippy `-D warnings` +
test incl. the new switch test + snaps); windows
still in progress at record time, no windows
claim. Local cargo test was killed before
completion (12-lane CPU contention); CI is the
gate of record. ohmyrust audit --changed:
0 errors, 3 pre-existing warnings (rest.rs size/
clone density/raw-bool elsewhere).

## Left (named, not hidden)

- Placement third-down, reading-row first jump,
  older-history paging, folded code-block
  expansion, local (not UTC) dates — unchanged.
- Restore is offset-based, not row-anchored (r48).
- Not release-ready: unsigned, no device test.
