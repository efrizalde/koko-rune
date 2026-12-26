# behavB r42 — quote-chip persistence across restarts

Base `origin/main` 4f67de0 (r41 merge). Audit §4
(behaviors-left vs v1 6b5042c, still latest main at
lane start): image viewer, quote persistence,
declined variants, local clock all still owed.
Picked quote persistence — the bounded slice with
existing plumbing (stash already serializes chips).

Record (v1 `apps/gpuix/src/composer/drafts.ts` +
`quotes.ts` at 6b5042c): citation chips ride the
stored per-thread draft, so a restart restores them
in place; one draft holds at most `MAX_QUOTES` (8).
Rune held staged terminal chips in memory only —
restart lost them while stash entries kept theirs.

Landed: staged chips persist to own-KokoRune
`composer-quotes.json` (same row shape as the stash
file, shared serializer/parser), loaded live-only
at startup with ids continuing past restored chips
and the stash maximum. Every mutation (stage,
remove, comment edit, send settle, stash/restore)
saves on the next frame via a serialized-change
check in `poll`; seeded scenes and tests write
nothing. Corrupt file follows v1 persist: moved
aside under a dated `.corrupt-` name (newest 3
kept) with one startup notice, or left untouched
with saves blocked when it cannot move. Parse
skips malformed/blank/duplicate-id rows and caps
one thread at 8. A failed write is named once per
change, never pretended stuck.

Tests: round-trip + bounds (duplicate/blank/ninth
chip), corrupt-file preservation + save/load back.

Still owed (§4): read-image viewer, message/file
quote chips, draft text/attachments persistence
(chips only here), declined-question variants,
transcript footer local clock, queue-tray sections.
Seeded scenes unchanged; no parity claimed.
Not release-ready: unsigned, no device test.
