# Round68 projects: Activity children, own name, marks

Lane `feat/r68-projects` off origin/main `ff431ce`.
Judge: koko v1 `4dcaca7` (v0.5.8), `sidebar/activity.ts`
+ `sidebar/rows.tsx` read as text via gh api, plus
`parity/r5/reference-4dcaca7/projects-*-1280x820.png`
(Alpha/Beta/Gamma cards, Add menu open) and
`docs/projects-r67.md` / `docs/settings-projects-r67.md`
/ `docs/refs-4dcaca7.md` (projects = Settings revamp
#2479, already ported in r67; its remaining fields need
the `Project`/`ProjectRow` parse in main/daemon, and
settings-general is another lane, so this lane stays in
`src/projects.rs`). No parity % claimed vs 4dcaca7.

## Gaps fixed (v1 evidence at 4dcaca7)

- Activity children (`activity.ts` descendants +
  `rows.tsx` ChildRow): a nested delegated child
  (machine-tagged, parent named — main `nested_child`)
  was painted as its own section row and counted in
  the section header. It now attaches under its root
  in the root's section, uncounted, and is never
  promoted when the root is filtered out. Child paint
  is v1's 28px form: provider mark, title at ink 0.82
  (settled ink in Settled, `Agent`/`Subagent` when
  untitled), failed octagon / check at the right while
  not working. Children alone no longer suppress the
  Activity empty row.
- Own project name (`activity.ts`
  `activityProjectName`): the Activity bottom line and
  spoken label now name the thread's own project when
  it differs from the listed project's
  (`own_project_name`), instead of always the card's.
- Provider mark (`rows.tsx` ThreadRow/ChildRow
  `ProviderMark kind size={12}`): Activity rows always
  painted the Claude asterisk. Non-Claude kinds now
  paint their real brand mark (`settings::provider_mark`);
  Claude and seed rows (no kind) keep the asterisk the
  reference frames paint.
- Untitled paint (`rows.tsx` `thread.title ||
  'Untitled'`): an untitled Activity row painted a
  blank title line (the aria label already said
  Untitled since r67).
- Filled pin (`rows.tsx` `pinFilled`): the pinned
  hover action and the resting pinned status glyph
  used the outline pin; both now paint the filled
  pin, the outline staying the unpinned hover action.

## Remaining

- Child reveal Dismiss + dismissed-children store,
  children expand/collapse toggle and tree rails,
  local (non-remote) children list, omitted counts
  and settled-by-settledAt order (no `older_at` field
  locally), failed+busy / activity-working /
  monitoring signals, manual-settled distinction,
  hover prefetch, Reveal fade, `threads.unread.set`,
  card-press split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md` (members/roots/
  task_prefix/coordinator parse, cleanup worktrees,
  add/clone header actions, skeleton).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `nested_children_attach_to_root_not_sections`.
fmt run; compile/test/clippy on CI (memory-tight lane).
