# Terminal/find/search r36 (behaviors §5–6)

Base `176bad9` (origin/main, round35 merge). v1 judge read
at latest main `6b5042c` (pin/refs still `3a8730e`, chase
is a parallel lane): `nav/Sessions.tsx`,
`nav/sessionPickerModel.ts`, `find/{FindBar,keys,model}.ts(x)`,
`packages/koko-client/src/searchText.ts` (grapheme widening).

Audit first: §5 terminal votes/badges/per-tab close/resize/
notifications landed r29, context menu r11; §6 archived-hit
jump + find paging window landed r32, ⇧⌘G already stepped
back. Picked the disjoint remainder that fits one lane:
sessions picker paging, find ⇧Enter, find NFD matcher.
Terminal agent-CLI menu / cursor blink+inactive outline
stay owed (named below, not touched).

## Became real

- Sessions cursor paging (v1 `SessionPager`): per-provider
  streams (buffered batch, offset, cursor, seen cursors),
  newest-first merge filling 100-row pages, an unfetched
  head blocks merging until its batch lands or the
  provider fails, 4 fetch rounds per load before the page
  comes back short, duplicate session keys seen once,
  repeated-cursor guard with v1 copy ("The agent repeated
  a session page. Refresh to try again."). Short tail
  pages top up on Load more instead of starting a new
  page. Previous/Next/Load-more row (v1 labels; Next only
  on a full page), loaded pages revisit without refetch,
  selection resets per page. Empty batch with a next
  cursor reads "No matches in this batch / Load more
  sessions to keep looking." (v1).
- Sessions refresh button (`sessions-refresh`, header):
  drops pages/cursors/errors and re-asks every provider
  from a null cursor; generation guard drops stale
  answers (existing).
- Find ⇧Enter steps to the previous match (v1 FindBar
  `onSubmit` shift). Rune's submit carries no modifiers,
  so the find field previews the key itself
  (`on_key_preview`, plain Shift+Enter only — composer
  Shift+Enter elsewhere is untouched).
- `find_ranges` is v1's daemon-mirrored matcher
  (`find/model.ts`): per-char lowercase + NFD decompose
  (rune-unicode tables, already in the tree through rune;
  now a direct dep at the same rev), canonical mark
  ordering, character-edge rule (starter + combining
  marks; Hangul jamo one character), ranges widened to
  whole grapheme clusters and merged. Composed and
  decomposed spellings cross-match; a starter never
  matches half of a letter carrying a further mark.
  Palette-local accent folding (`rest.rs`) unchanged.

## Left (named, not hidden)

- Sessions: agent/project filter chips, provider
  availability check + marks, machine scope (v1
  `sessionSource.ts`) — the refresh button sits in the
  header until the chip row lands.
- Terminal: agent-CLI menu, cursor blink/inactive
  outline, blink/overline paint, context-menu keyboard
  nav, Ctrl+2 / Ctrl+Shift+- (no Rune keyChar).
- Find: placement third-down (centres today), reading-row
  first jump, older-history paging daemon path,
  closing-find position restore, local (not UTC) dates.
- Not release-ready: unsigned, no device test. Seeded
  scenes untouched (sessions/find bars are live-only
  surfaces; no snap change claimed).
