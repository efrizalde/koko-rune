# Round67 projects: mention wake, empty rows, header order

Lane `feat/r67-projects` off origin/main `62cc69b`.
Judge: koko v1 `4dcaca7` (v0.5.8) read as text via
gh api (`sidebar/model.ts`, `sidebar/activity.ts`,
`sidebar/rows.tsx`, `nav/overlay.tsx`,
`shared/state/sidebarOrganize.ts`). Delta
`44e1640..4dcaca7` (313 commits) touches projects
only in settings (`settings/Projects.tsx` revamp —
settings lane, untouched here) and daemon project
memory (r66), so this is worst-parity gap closure:
projects 88.67 vs reference-fa16153 (old pin, as
labelled; no measurement vs 44e1640/4dcaca7 yet).
r66 project memory/accounts/titlebar verified in
tree, not redone.

## Gaps fixed (v1 evidence at 4dcaca7)

- Mention wake (`activity.ts` `activityRows`): a
  snoozed group holding an unseen personal mention
  no longer leaves for Snoozed; it lands by the
  normal precedence (pinned > blocked > working >
  settled/active). Extracted `activity_section`.
- Mentions lead Active (`activity.ts`): newest
  mention first, rest keep order; `newest_mention`
  is v1 `newestMentionAtByGroup`.
- Bell shown set (`model.ts` `buildRows`): mention
  group ids paint under the attention filter even
  with no attention claim (`shown`).
- Activity empty row (`model.ts` activity branch):
  no rows paints "No activity yet", the bare filter
  copy (no period) with clear, or the caught-up
  line — previously blank when projects existed
  with no threads, or the Projects copy.
- `__filtered` above Recents (`model.ts`): filter
  empties projects but free chats show paints
  "… in projects." with Show all threads;
  empty-space row likewise paints before Recents.
- Clear button exact (`rows.tsx` `MessageRow`):
  "Show all threads" resets only the three
  dimensions, never the bell; bell-alone
  `__caught-up` offers no button (ours cleared the
  bell and always offered one).
- Filter menu picks close (`nav/overlay.tsx`):
  Agent/Tag are plain MenuItems and close on pick;
  only the hide-empty/group-by-worktree checkboxes
  keep the menu open. Ours kept it open for all.
- Hover second action (`rows.tsx` reveal +
  `model.ts` `settleOf`): both views settle/reopen
  (settled reopens, idle/failed settles); Archive
  only for running/pending Projects rows, nothing
  for running/pending Activity rows. Ours archived
  from every Projects row.
- Activity row spoken label (`rows.tsx` `ThreadRow`
  aria-label): recap, snoozed wake, and mention
  count now spoken in v1 order after compare,
  before the next-turn pick; empty title reads
  Untitled. Project stays unspoken without a
  machine, as v1.
- Section header trailing order (`rows.tsx`
  `SectionLabel`): mark-all, filter, add project,
  Activity New thread last (ours put New thread
  first). Filter button lights for dimensions or
  (Projects view) hide-empty only — the bell and
  Activity hide-empty no longer light it.

## Remaining

- Activity children nesting, omitted/settled counts
  and settled-by-settledAt order, failed+busy /
  activity-working / monitoring signals (no local
  fields), manual-settled vs older_at distinction,
  hover prefetch, Reveal fade, pinFilled,
  `threads.unread.set`, card-press active/inactive
  split and worktrees re-seed (main.rs, r60 owed).
- No parity % claimed vs 44e1640/4dcaca7; seeded
  scenes unchanged except Activity header order.
  Not release-ready: unsigned, no device test.

## Gate

Units: `mention_wakes_snoozed_and_shows_under_bell`,
`empty_copy_matches_v1_message_rows`,
`activity_row_label_matches_v1_aria`. fmt run;
compile/test/clippy on CI (memory-tight lane).
