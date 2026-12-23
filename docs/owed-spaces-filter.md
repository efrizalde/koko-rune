# Owed: project space filter

Recorded from v1 `49fe014` (latest main, 0.4.3,
re-verified at lane start):
`packages/koko-client/src/spaces.ts` (`inSpace`,
`SPACE_COPY`), `apps/gpuix/src/spaces/{current,store,
RailSpaces,add}.ts(x)`, `sidebar/model.ts`,
`sidebar/rows.tsx` (`EmptySpaceRow`), `nav/Palette.tsx`,
`nav/attention.ts`. Round-6 owed list (usage dialogs,
terminal VT, spaces filter, agent toasts): this was the
highest-value item that lands complete in one lane —
usage dialogs are four dialogs, terminal VT is a full
emulator, agent toasts need event plumbing. The other
three stay owed, named below.

Before this lane the rail toggle was paint-only:
`spaces.list` was only read when the new-space dialog
opened, `ProjectRow` carried no `space_id`, and nothing
filtered. A live user with two spaces saw every project
in both.

## Landed

- Wire: `Project.space_id` parses into
  `daemon::ProjectRow` and the sidebar `Project`
  (absent/null/blank = none: free chat, daemons without
  spaces).
- `spaces.list` reads on connect (v1 `loadSpaces`;
  silent on RPC failure so a spaceless daemon leaves
  the filter off, transport loss still ends the
  session) and re-reads on `spaces.changed`;
  `spaces.placements_changed` also refreshes the lists
  so a moved project's `space_id` follows (v1
  `followSpaces`).
- Active space is v1 `currentSpaceId`: a still-valid
  active id survives a re-list, otherwise the first
  space scopes the app. No all-spaces state once spaces
  exist; `None` only while none are known. Rail tiles
  and the section space name paint only with 2+ spaces
  (v1 `RailSpaces`/`SectionLabel`); pressing the
  active tile is a no-op (v1 `activateSpace`), not a
  toggle-off.
- Filter (v1 `inSpace`: no active space, no project,
  free chat, and not-yet-loaded projects always show):
  sidebar Projects list, Activity list, palette
  threads/archived/tasks/projects, and Next-attention.
  Recents (free chat) always show. Flat thread indices
  are preserved across hidden rows.
- Empty space (v1 `empty-space` row, Projects view):
  "No projects yet", the drag hint when another space
  exists, and Add project. Activity keeps its message
  rows.
- Adding lands in the active space (v1
  `addProjectToCurrentSpace`): repository and group
  `projects.add` carry `space_id` when a space is
  active, and the optimistic card joins that space so
  it stays visible under the filter.
- Seeded scenes unchanged by construction (no spaces
  seeded, filter off); no v1 reference PNG with 2+
  spaces, so no Δ8 claimed. Unit tests cover the list
  fold, `inSpace` edges, palette/attention scoping,
  add-to-space, and the wire `space_id` in the
  fake-daemon group-add frame.

## Owed, named

- Space editor depth: rename/recolor/logo
  (`spaces.update`), delete (`spaces.delete` +
  moved-to fold), reorder (`spaces.reorder`), move
  project to space (context menu + rail drag,
  `spaces.place`), palette switch rows + Ctrl+1..9,
  attention dots on rail tiles, tile initials/colors
  beyond the current single initial.
- Active-space persistence across restarts (v1 nav
  prefs) and per-space remembered chat / switch
  feedback (`spaces/current.ts` switching half):
  session state here, first space on each connect.
- Composer project picker, notes page, tasks page
  project rail, and sessions picker space scoping
  (v1 scopes those too; the sidebar/palette/attention
  surfaces above are the daily-driver set).
- Rest of the round-6 owed list, untouched this lane:
  usage dialogs (pooled/redeem/pricing/quota-source,
  docs/usage-limits.md), terminal VT emulation
  (docs/terminal-r5.md), agent toasts
  (docs/notify-single.md).
