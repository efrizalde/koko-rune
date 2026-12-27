# Projects r48 (vs v1 7d6028d)

Lane `feat/proj-r48` off origin/main `f28121a`.
Projects surface 95.6700 (95.84/95.50) at r47 measure.
v1 judge: `sidebar/model.ts` (`isFiltering`,
`filterSummary`, `filterEmptyText`, `threadAgents`,
`providerLabel`), `sidebar/rows.tsx` SectionLabel filter
menu, `packages/koko-client/src/threadTags.ts` at
`7d6028d`, plus `parity/r5/reference-7d6028d/projects-*`.

## Audit

Eye-check vs refs: add menu, cards, Pals section on ref
geometry; residual is text AA (local CpuPainter snap from
the shared-target binary 95.75/95.47 light/dark Δ8, same
band as the r47 CI measure). No structural parity slice
left on this surface worth faking.

Behavior gap (owed since r38): the filter was
threads-only. v1 `SidebarFilter` has three dimensions —
threads (all/pinned/working), agent, tag — and wire
`tags` (#307) were dropped entirely in `parse_lists`.

## Landed

- Wire `tags` ride `ThreadRow` → `Thread`, normalized
  like v1 `normalizeThreadTags` (trim, collapse inner
  whitespace, case-insensitive dedupe first-spelling,
  24-char cap, 8-tag cap).
- `Ui.agent`/`Ui.tag` dimensions compose in `shown()`
  (both views, Recents, Activity — every `shown` caller),
  `filtering()` includes them, header summary is v1
  `filterSummary` ("Pinned Codex · urgent"), empty copy
  is v1 `filterEmptyText` ("No Codex threads tagged
  urgent"); bell-alone caught-up line unchanged.
- Filter menu gains v1 Agent section (only past one
  kind, label-sorted, chosen kind always listed) and Tag
  section (only with tags in use, first-spelling sorted,
  tag glyph); picking composes without closing. Clear
  filters resets all three dimensions, not the bell;
  the empty-state "Show all threads" does the same.
- Seeded scenes unchanged (seed rows carry no kind/tags,
  menu sections stay hidden) — no Δ8 movement claimed.

## Owed

- Tag chips on thread rows + tag editor (v1
  `TagChips`, click-to-filter); full Folders editor
  (preview/alias/access/browse/locate) from r38;
  remote `projects.browse`.
- Not release-ready: unsigned, no device test.
