# Round90 sidebar: section-header keys, space/summary swap, button names

Lane `feat/r90-sidebar` off origin/main `941b6d4`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text
(`apps/gpuix/src/sidebar/rows.tsx` `SectionLabel`,
`sidebar/model.ts` `isFiltering`/`filterSummary`).
No parity number vs `4dcaca7` claimed; seeded scenes
paint no filter summary and no second space, so
seeded header paint is unchanged.

## Gaps

- Unkeyed sibling shift under the sidebar section:
  the filter summary dot + label painted unkeyed in
  the section row, ahead of the unkeyed grow spacer
  and trailing cluster, so toggling a filter shifted
  unkeyed sibling identity (Rune debug warning).
- The active space name painted alongside the filter
  summary. v1 `SectionLabel` paints the space name
  only while not filtering
  (`{text && !filtering && ...}`); the summary takes
  its place.
- The trailing buttons carried their keys as labels
  ("filter", "add-project", "activity-new-thread")
  and no tooltip. v1 names them "Filter threads",
  "Add project", "New thread", tooltip matching,
  dropped while the button's own menu is open
  (`tooltip={menuOpen ? undefined : 'Filter threads'}`).

## Port

- `sidebar` section row (src/main.rs): summary dot
  keyed `section-filter-dot`, summary label
  `section-filter-summary`, spacer `section-spacer`,
  trailing cluster `section-trailing`; the space
  label was already `section-space`. Every child of
  the row is now keyed, so the summary/space swap
  cannot shift a sibling.
- Space name gated on no filter summary (the local
  spelling of v1 `!filtering`: `ui.summary()` is
  `None` exactly when the three filter dimensions
  are clear; the bell is not a dimension, as in v1).
- Filter / add-project / activity new-thread get
  v1's label + tooltip, tooltip suppressed while
  the filter/add menu is open.

## Remaining

- Summary pop animation (v1 `usePopOnChange` +
  `popAnimation` on the summary label), mark-all
  disabled semantics at zero (paints dimmed, press
  still lands as a no-op), create-coordinator
  draft-purpose plumbing, remote-machine paging,
  and the r67 remainder list (hover prefetch,
  Reveal fade, `threads.unread.set`, worktrees
  re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `section_header_summary_keys_and_space_swap`
(src/main.rs: space paints unfiltered, keyed
summary pair replaces it while filtering, spacer/
trailing keyed throughout, clearing restores).
Verification recorded in the lane report; full
compile/test/clippy on CI.
