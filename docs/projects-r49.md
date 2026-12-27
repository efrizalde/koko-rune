# Projects r49 (vs v1 7d6028d)

Lane `feat/proj-r49` off origin/main `53e4a79`.
Projects surface 95.6700 (95.84/95.50) at the r48
merged measure vs `reference-7d6028d`.

## Audit

Paint is AA-only, as r48 already found: add menu,
cards and the Pals section sit on ref geometry and
the residual is text AA. No structural slice worth
faking for Δ8. So this lane takes the behavior r48
left owed — tag chips on thread rows + the tag
editor (v1 `sidebar/rows.tsx` `TagChips` /
`startTagging` / `commitTags`, `threadTags.ts` at
`7d6028d`) — which also closes the matching
`docs/behaviors-r48.md` §7 projects tail item in
part (Activity agent/tag filters already landed
r48 via `shown()`; chips now paint there too).

## Landed

- `projects::tag_chips`: v1 geometry (h16, px6,
  radius 999, max-w 80, ink wash 0.07 / 0.16 when
  the chip's tag is the active filter, hover 0.14,
  label 11/500 ink 0.72 truncated), first tag only
  plus a non-press `+N` chip naming the rest.
  Paints on Projects/Recents rows (after the draft
  marker, v1 order) and Activity top lines; the
  title truncates, the row never breaks its line.
  Pressing the chip toggles `projects_ui.tag`
  (v1 mouse-down toggle; Rune's nested press keeps
  the row from also opening — frame-tested).
- Tag editor: palette `Tags…` beside Rename thread
  (v1 context-menu label; no thread context menu
  exists here yet, so the palette is the entry,
  like Rename). Seeds the comma field from the
  thread's tags selected whole, placeholder
  `urgent, waiting`, aria `Tags for {title}, comma
  separated`; Enter/check commits, Escape/X
  cancels; opening it closes an open rename and
  vice versa.
- Commit mirrors rename: parse through
  `normalize_tags` (daemon bounds), optimistic
  paint, live `threads.update {thread_id, tags}`
  queued/coalesced in the palette outbox, refusal
  or offline drain rolls the tags back and names
  `Tags failed: …`; unchanged sends nothing;
  seeded rows tag locally only; a no-id live row
  refuses by name. Identity resolves by the daemon
  id captured at entry.
- Seeded scenes unchanged (seed rows carry no
  tags, chips/editor stay hidden) — no Δ8 movement
  claimed; projects stays 95.6700 vs 7d6028d refs.

## Owed

- Thread context menu itself (v1 `Tags…` + `T`
  row-focus shortcut live there); blur-commit
  (v1 commits on blur, here Enter/check only,
  like rename); full Folders editor
  (preview/alias/access/browse/locate) and remote
  `projects.browse` from r38; hover pin/archive
  rows, mark-all-read depth, reorder drag,
  rename/remove project menus, sticky header
  (behaviors-r48 §7).
- Not release-ready: unsigned, no device test.
