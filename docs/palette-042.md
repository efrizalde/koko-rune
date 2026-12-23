# Palette ranking (v1 0.4.2, 9d88482)

Port of the palette-search delta audited in
`docs/v1-081d21c-delta.md` §9d88482 (v1 judge:
`apps/gpuix/src/nav/paletteSearch.ts`). All in
`src/rest.rs` (`palette_items`, `PaletteQuery`).

## Ported

- `PaletteItem` carries `keywords` and label `highlights`
  (byte ranges). Thread keywords are title + project
  name, so a keyword-only thread match is by construction
  a project-name match; project-name-only matches now
  list (pre-delta they did not). Recents are free chats
  with no project name, so their keywords are the title
  alone (the "Recents" meta is a section label). Other
  groups carry their label as keywords.
- Four-tier stable ranking for thread rows: exact-accent
  label, exact-accent keyword-only (project name),
  folded-only label, folded-only keyword-only. Input
  order holds inside every tier (stable sort). Non-thread
  groups (Suggested, Tasks, Projects — the groups
  koko-rune has; v1's Notes/themes groups do not exist
  here yet) keep one tier for label and keyword matches.
- Highlight ranges come from the label match only:
  exact-accent ranges when the label matches exactly
  (keywords not consulted), else folded ranges, else
  none — a project-only match highlights nothing. Rows
  paint the ranges washed; no-range rows keep the
  truncating single label the refs pin.
- Browse vs search: no query lists the first
  `PALETTE_THREAD_BROWSE_LIMIT` (40) active threads; a
  typed query filters the full active list, so a match
  past the browsing slice still appears.
- Archived/daemon-matched rows are untouched by the
  ranking and only gain label highlight ranges, as in v1.
- Accent folding is palette-local (`fold_palette`):
  lowercasing plus Latin diacritics to base letters,
  combining marks dropped (composed and decomposed
  spellings cross-match), æ/œ/ß/þ expanded.
  `search_rpc::find_ranges` keeps its documented
  lowercase-only find-bar semantics; the two matchers
  deliberately differ, as v1's palette search
  (`searchText.ts`) and find ranges do.

## Owed / honest gaps

- **Newest-first within a tier is not ported.** v1 sorts
  threads `updated_at` descending before ranking; the UI
  `Thread` model in `src/main.rs` carries no
  `updated_at` (the daemon row in `src/daemon.rs` does),
  so input order here is project order then recents, and
  the 40-thread browse slice is the first 40 in that
  order, not the 40 most recent. Carrying `updated_at`
  through the UI thread model (seeded rows included) and
  sorting before ranking/browse is the follow-up; it was
  kept out of this slice to avoid a broad `src/main.rs`
  change under concurrent lanes.
- Folding covers Latin scripts; v1's `searchText.ts`
  folding table was not re-derived character by
  character, so exotic folds beyond the table in
  `fold_palette_char` may differ.
- Notes/themes palette groups do not exist in koko-rune
  yet, so their single-tier behaviour is only ported for
  the groups that exist.
- Highlight wash styling is from existing tokens, not a
  captured v1 ref (no query-typed palette ref exists);
  segmented labels clip instead of truncating with an
  ellipsis.
