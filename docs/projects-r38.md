# Projects r38 (vs v1 6b5042c)

Lane `feat/proj-r38` off origin/main `28ce2f9`. v1 judge:
`dialogs/NewProject.tsx`, `dialogs/Folders.tsx`,
`dialogs/GroupProject.tsx`, `sidebar/model.ts`,
`packages/koko-client/src/{types,projectRoots}.ts` at
`6b5042c`, plus `parity/r5/reference-6b5042c/projects-*`.

## Audit gaps found

- Add menu opened a typed-path dialog; v1 picks folders
  with the system panel (Repository: several at once since
  #1822/NewProject; Group: the parent folder, then the
  checklist sheet; sheet Change… re-picks). No multi-folder
  flow at all.
- Section menus (view/filter/add) were root-absolute at
  hardcoded y199/201: with the 6b5042c Pals section pushing
  Projects down, they opened over Pals, detached from their
  buttons. Projects scenes also seeded no Pals section, so
  the frame sat ~56px above the refs (projects 92.00/87.01
  light/dark at r37 measure, worst dark frame after
  onboarding).
- Fake seeded leak live: live startup painted the seeded
  Alpha/Beta/Gamma fixture cards + recents pre-connect, and
  forever when kokod was down.
- Cards: wire `kind: "group"` was dropped in `parse_lists`
  and `apply_lists` forced `group: false`, so live group
  cards painted as singles; every list refresh reset
  collapsed/settled-open; an optimistic add card was wiped
  by a refresh landing before its settle; the group
  optimistic card carried an empty path.
- Search palette could not find free-chat (Recents)
  threads, and its empty state ignored them too.

## Landed

- System folder panel: Repository `open_folders` (one
  folder adds straight away, several open the v1 NewProject
  sheet — "{n} folders picked. Choose the main folder.",
  radio rows, supported/unsupported helper copy verbatim,
  Create inert without `projects.roots.v1`); Group
  `open_folder` → checklist scan; sheet Change… re-picks
  and rescans, edited name survives, cancel keeps the
  sheet. Panel failure falls back to the typed-path dialog
  with the failure named under the section header.
- Multi-folder create: Main adds via the existing
  optimistic `projects.add` (extra folders ride the
  request); on settle the folders review opens (main
  pinned, extras removable, read-only badge, Cancel drops
  the draft) and Save sends `projects.roots.apply`
  {project_id, expected_revision: 0, roots:[{id:null,path,
  alias:null,access:"read_only"}]} (v1 `applyParams` shape);
  busy until settle, failure/connection-loss keeps the
  draft with the error named. This is the bounded slice of
  Folders.tsx for a just-created project.
- Menus root-anchor offset by `pals_ui::section_height`,
  so they track the Projects row at any Pals height
  (inside the sidebar they paint under the list);
  projects scenes seed the empty Pals section ("No Pals
  yet") like the 6b5042c refs.
- Live startup clears seeded projects/recents/transcript;
  seeded scenes unchanged. First live list also cannot
  resurrect fixture cards (optimistic preservation only for
  adds actually in flight).
- `kind: "group"` rides ProjectRow → card; fold state
  survives refresh by project id; in-flight optimistic
  cards survive refresh until settle (dropped once the
  daemon list carries that folder); group optimistic card
  carries its path.
- Search palette includes free chats ("Free chat" group
  label, flat index intact) in results and empty state.

## Measure

Local seeded snaps (CpuPainter) Δ8 whole-frame vs
`reference-6b5042c` projects: light 92.00 -> 95.73, dark
87.01 -> 95.44 (committed parity PNGs vs new local snaps;
CI re-snap owed at merge). Eye-checked light/dark: Pals
section, Projects row, add menu and cards on ref geometry.

## Owed

- Full Folders editor for existing projects: alias/access
  editing, `projects.roots.preview` problems, Add
  folders…/Add a project…, remote `projects.browse`,
  locate/locate-main, revision conflicts (stale draft).
  Candidate access (git → read_write) needs preview; the
  review saves read-only and says so.
- Filter agent/tag dimensions (v1 `SidebarFilter`); ours
  is threads-only (All/Pinned/Working + hide-empty).
- Remote-machine folder browsing (`projects.browse`) for
  projects on another computer; panel is local-only.
- Projects search palette still has no live trigger (the
  command palette is the live search); seeded scene only.
- Not release-ready: unsigned, no device test.
