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
- **Group sheet** (v1 `dialogs/GroupProject.tsx` +
  `groups/Checklist.tsx` + `koko-client/groups.ts`, width
  512, pad 20/20/20/16, gap 16): "New group project" 17/600
  over "Agents work in the group folder and can change any
  repository you select." 13 secondary. **Group folder**
  field (folders glyph 14, path 13 truncate, ghost
  "Change…"), **Name** field (scan's folder name unless
  edited). **Repositories** header 13/500 secondary with
  "N of M selected" 12 tertiary right (hidden while
  loading). Checklist well (pad 4, radius lg, borderLight,
  ink .015 fill): rows 32, pad 8/10, gap 10, radius sm,
  hover ink .04; 16px checkbox radius 5 (off 1.5px ink
  ring, on accent + white tick); `.` row carries folders
  glyph 14 + mono hint "the group folder itself", deeper
  repos mono relative-path hint; name 13/500 (tertiary when
  unselectable); trailing branch glyph 12 + branch 12
  tertiary (mono when detached), "Added" badge, or
  "Submodule of X" badge. Nothing ticked initially;
  submodules listed dimmed, not selectable. Loading: three
  skeleton rows (disabled checkbox, 8px bars 42/30/48% +
  44) and "Looking for git repositories in {folder}…" 12
  tertiary. Empty: "No git repositories in {folder}" 13/500
  over "Koko looked two folders deep. Add a deeper folder,
  or pick another group folder." 12 secondary, centred.
  Helper above buttons 12 (tertiary while invalid):
  "Select at least 2 repositories." / "Select 1 more
  repository." / "{n} repositories. Each keeps its own
  branches, commits and pull requests." / with `.`:
  "{n} repositories, including the group folder. Koko
  leaves the other repositories' folders out of its
  snapshots." Already a project: "{folder} is already a
  project." + ghost "Open it", Add disabled. Scan/add
  errors paint red 12 in the sheet; toggling clears. Add
  needs scan + 2+ members + name + not existing; busy
  paints "Adding…", cancel disabled, sheet stays until the
  project exists; submit is `projects.add { path, kind:
  "group", members }` (members `.` first then by path,
  name only when edited). "Add folder…" (local) rescans
  with `include`, deeper repo arrives ticked with "Added".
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
(feat/parity-projects2). Group create (feat/r5-projects-group)
continues from the dialog ("Continue") into the v1 checklist
sheet above: `projects.scan_repos { path }` on open (skeleton
rows + scanning line, nothing ticked, submodules dimmed),
tick 2+ members, "Add group" appends the optimistic group
card and sends `projects.add { path, name, kind: "group",
members }` (name always sent; v1 omits it when unedited),
sheet busy "Adding…" until the settle adopts the daemon id
and closes it, or removes the card naming the failure in the
sheet. Scan failure and no-client settle named in the sheet
("Couldn't look for repositories: …"), already-a-project
paints "Open it", Change… returns to the path dialog
prefilled (no system folder panel yet). Fake-daemon session
test covers scan parse + group params + error settle; frame
test covers scan→pick→add→error→retry. Seeded `projects`
snap unchanged (sheet is interaction-only, no scene):
Δ8 92.14/92.32 light/dark vs
`parity/r5/reference-b482d8f/projects-*` before and after
(byte-identical local re-snaps; committed parity PNGs
measure 92.12/92.29),
judged visually.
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
Not claimed: system folder panel (so group "Add folder…"
deeper-repo include and ⌘↵/Esc sheet keys are owed),
agent/tag filter sections,
mark-all-read (no unread model yet),
Working/Snoozed/Settled activity sections + settle/reopen
(no local running/snoozed/settled statuses yet), reorder
drag, rename/remove context menus, sticky section header.
