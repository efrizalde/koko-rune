# R3 projects — v1 record (rust-anything, judge = b482d8f)

Recorded from v1 source at `b482d8f` before porting (no
projects-specific reference capture exists yet; the sidebar
refs in `parity/sidebar/reference-b482d8f/` cover the resting
Projects list, and Δ8 is measured against those).

## Surface (v1 `sidebar/rows.tsx`, `sidebar/model.ts`,
## `sidebar/activity.ts`, `groups/add.ts`, `nav/overlay.tsx`)

- The sidebar section header reads **Projects** (14/500,
  ink .78) with a 12px chevron; it is a menu (min-width 164)
  switching the sidebar view: **Projects** (folder-library
  glyph) / **Activity** (pulse glyph), radio-checked.
  Trailing controls, always visible: mark-all-read, filter,
  add-project (folder-add), each 24px, glyph 15.
- **Filter menu** (min-width 192, align end): label "Show",
  radio rows All threads / Pinned / Working; separator;
  checkbox "Hide empty projects" (Projects view only);
  agent/tag sections when present; "Clear filters" while
  filtering. While filtering the header shows
  "Projects · Pinned" (summary, ink .7). Empty results paint
  a message row ("No pinned threads" / "No threads are
  working") with a ghost "Show all threads" button; all
  projects hidden by hide-empty paints "Show empty projects".
- **Add menu** (width 288): two described rows —
  "Repository…" / "One folder, usually one git repository."
  and "Group of repositories…" / "A parent folder with
  several git repositories inside. Agents see all of them."
  (`GROUP_COPY`). Repository picks a folder with the system
  panel (remote: folder-browser dialog), then
  `projects.add { path, name? }`; group picks the parent
  folder then opens the repo checklist sheet
  (`projects.scan_repos`).
- **Grouping**: Projects view = one tinted card per project
  (header 28–30px, folder mark, 14/600 name, coordinator /
  new-thread / disclosure-chevron actions; thread rows 28px
  inside; Archived row when the project has archived
  threads), then Recents. Disclosure collapses the card to
  its header. Activity view = flat sections Pinned / Active /
  Working / Snoozed / Settled with counts.
- **Search**: sidebar magnifier opens the palette; results
  group under headings including **Projects** and Threads.
- Menu rows (`nav/overlay.tsx` MenuItem): min-height 26,
  padding 8, radius 8, gap 8, icon 16 ink .8, described rows
  pad 5/6 with 12px muted second line; checked shows a 12px
  check; panel padding 4, radius 12.

## Port slice (this lane)

`src/projects.rs`: view/filter/hide-empty org controls with
the three menus above, collapse/expand per project card,
Activity grouping (Pinned/Active from local statuses),
palette-style search grouped Projects/Threads, and the
create flow as a dialog (path + optional name, name derived
from the folder) that appends an optimistic card and queues
`projects.add { path, name }`; poll drains repository
creates to the daemon client and the settle adopts the
daemon id or removes the card naming the failure
(feat/parity-projects2; group creates stay recorded until
the `projects.scan_repos` checklist lands).
Activity rows paint the v1 46px two-line form (title over
project name; Recents read "Free chat"); the Activity header
gains the new-thread tool. Menus anchor to their triggers
(view start, filter/add align-end, 4px below the section
row); the filter tool paints active while filtering or
hide-empty is on; filtering force-opens collapsed cards;
an empty open project paints "No threads yet".
Seeded scenes (light+dark, 1280x820, snaps in `parity/`,
CI snap capture):
`projects` add menu over the resting list, `projects-filter`
Pinned filter + filter menu, `projects-activity`,
`projects-search` palette, `projects-create` dialog with a
typed path. No v1 reference capture exists for these
surfaces, so no Δ8 % is claimed for them; the resting list
under the menus is the R1 sidebar surface (96.34/96.18 vs
b482d8f refs) and the section-row label geometry is
unchanged from that capture. Snaps judged visually against
the v1 sidebar ref + audit tokens (AGENTS visual bar).
Not claimed: system folder panel, group repo checklist
(`projects.scan_repos`, so group `projects.add` with
members stays recorded only), agent/tag filter sections,
mark-all-read (no unread model yet),
Working/Snoozed/Settled activity sections + settle/reopen
(no local running/snoozed/settled statuses yet), reorder
drag, rename/remove context menus, sticky section header.
