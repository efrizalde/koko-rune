# Palette r71 (vs koko `4dcaca7` v0.5.8)

Base `origin/main` `5c0401f`, branch `feat/r71-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`), owed item in `docs/palette-r70.md`.

## Landed

- **Project command rows in Suggested.** v1 lists, after
  the space commands: `project-rename` ("Rename
  project…", `PROJECT_RENAME_COPY.palette`, only with a
  renamable project — the open thread's, or the draft's
  on new chat, never free chat — keywords `rename
  project name {name}`), `secret-add`, `project-add`
  ("Add project…", unconditional, keywords `add project
  folder repository open`), `project-add-group` ("Add
  group of repositories…", keywords `add group
  repositories multi repo monorepo folder`),
  `project-clone` ("Clone a repository from its
  address", only when `cloneSupported()`, keywords
  `clone git url address repository download new
  project`). koko-rune listed none of the four project
  rows. Now all four paint in v1 order around
  secret-add, below the seeded scene's fold (list
  `max_h` 347, ~10 rows visible; these start at row
  12), so the seeded palette snap is unchanged.
  Running them is real: rename starts the existing
  inline project rename (focused), add/add-group open
  the existing system folder panels through the handler
  `Tx` (palette closes first), clone opens the existing
  clone sheet. Clone gating reuses `clone_supported`
  (feature `projects.clone.v1`), the same gate as the
  add menu. Mapping honesty: v1 gates add-group on
  `useGroupsSupported()`; this client has no such flag
  and its add menu paints the group row
  unconditionally, so the palette matches the menu.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), space switch/rename inside Suggested (ours
  paint as a separate Spaces group below Projects),
  project folders/repositories (no folders/repositories
  dialog for an existing project here yet — rows would
  be dead, so not listed). Go back paints
  unconditionally here; v1 gates it on back history
  (or Settings open) — needs a seeded back entry, a
  `src/main.rs` seed change outside this lane.
- Notes/pulls page gating proper, once those pages
  exist; pending-child arm of `canMarkUnread`.
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork.

## Verification

`cargo fmt` on touched files; new test
`palette_project_commands_match_v1` (v1 order around
secret-add, rename keywords/action, clone hidden
without the feature and listed after add-group with
it, rename/clone run for real, no rename row on
new chat without a draft, draft project renames, add
rows stay on new chat); secret-add adjacency assertion
updated to the v1 order. Targeted check/test results
in the lane return; full gates left to CI per lane
rules (1.5 shared CPUs, 12 lanes).
