# Round90 projects: group repo badge

Lane `feat/r90-projects` off `941b6d4`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/rows.tsx`
(`ProjectHeader`), `apps/gpuix/src/groups/RepoBadge.tsx`,
and `packages/koko-client/src/groups.ts`
(`repoBadge`, `groupRowLabel`), read as text via
gh api. The gap was carried in
`docs/projects-r88.md` remaining ("group RepoBadge
+ member-count label"). No parity % claimed vs
4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

Rune painted a group project's header as a plain
name: no member count anywhere, and the header's
accessible name was the bare project name. v1
paints the quiet "N repos" capsule after the name
(18px, ink 0.06, 0.08 emphasized, 11/500
secondary, never truncates — the name does), a 6px
warning dot ahead of the count while a member is
missing on disk, hides both while renaming, and
speaks "name, group of N repositories" as the
header label. The count is `Project.members`
length, not `repos`: a member with no repository
identity yet drops out of `repos` but still counts.

- `src/daemon.rs`: `ProjectRow` carries `members`
  (wire `members` length) and `member_missing`
  (any member `status` other than `ok`), parsed in
  `parse_lists`; the group fixture asserts both.
- `src/projects.rs`: `repo_badge_label`,
  `group_row_label`, and the `repo_badge` capsule,
  pure words unit-tested; the optimistic group card
  badges its picked members until the refresh.
- `src/main.rs`: `Project` carries both fields from
  the row; `project_block` paints the badge after
  the name (emphasized on the active header) and
  speaks the group label.

Named deviations: v1 also emphasizes the badge on
header hover, which the Rune header does not track;
the badge hover card (folder, members, branches,
500ms) stays owed; the warning dot paints the
amber text ink, not a measured `t.warning` token.

## Remaining

- Badge hover card, draft marker on the header,
  truncated project-name tooltip, Create-coordinator
  header press/label/tooltip (needs the draft
  purpose + `coordinator.open` seam), New-thread
  header label/tooltip wording, project favicon
  plate on `ProjectMark`.
- Context-menu Settle row, Projects/Recents
  root-row mark dim, live run anchor, omitted
  counts, monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set` (r88 list).
- Pulls owed list in `docs/pulls-r88.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `group_badge_and_row_label_name_the_members`
(badge/row words, singular at one) and the
`parse_lists` group fixture (member count from the
wire length, missing flag). fmt, check, and
targeted test results are recorded in the lane
return; no parity % claimed here beyond that
evidence.
