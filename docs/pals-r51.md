# Pals memory search entries + scope popover keyboard (r51 lane PALS DEPTH)

Base: `origin/main` 82dbaa8. v1 judge: koko
`7d6028d` (re-verified latest main this lane).
Recorded from v1 as text: `settings/sections.ts`
(memory sections), `settings/Memory.tsx`,
`pals/memory.ts`, `pals/SavedMemories.tsx`.

## Audit (what was actually left)

behaviors-r49 §2 candidates for this lane: drag
reorder cards/groups, memory feed/popover +
settings-search entries, create model-picker
popover. Card drag landed r49 (groups have no v1
drag reorder — `GroupsSection.tsx` has none);
the memory feed (`memory.changed` re-reads of
loaded lists + scope counts) landed r37; the
scope popover existed as a mouse-only menu with
no highlight, no keyboard, and Escape fell
through to closing Settings. The settings-search
index had no memory entries, so v1 queries like
"whose memories", "preferences", "references",
"feedback" found nothing (tab keywords only
cover pals/remember/forget/saved/about you).
This lane takes the memory slice.

## Landed

- Settings search: `memory-scope` ("Whose
  memories") and `memory-entries` ("Saved
  memories") entries in `SEARCH_ENTRIES`, v1
  titles/keywords verbatim, landing on the
  Memory tab; `visible_tabs` surfaces Memory for
  their keywords and `open_section` deep-links
  both ids (query spent), same path theme/muse
  entries already used.
- Scope popover keyboard (v1 kit Select, as the
  General selects landed r48): trigger opens
  highlighting the shown scope (`scope_active`),
  active row takes the wash fill, Up/Down/Home/
  End move the highlight clamped (never wraps),
  Enter/Space pick the highlighted scope through
  the same `choose_scope` commit as a row press
  (same-scope noop, list remount + `memory.list`
  read queued), Escape/Tab close only the
  popover, innermost in the key chain. Row press
  also sets the highlight. Switching settings
  tabs closes the popover (like `select_menu`).
- Seeded `settings-memory-scope` scene unchanged
  in shape; its menu now paints the active-row
  wash on About you (the shown scope), matching
  v1's highlighted selected option. No v1 ref
  frame for this popover exists in the parity
  set, so no parity % is claimed.

## Honest deltas / owed

- No outside-click dismiss and no focus return
  to the trigger (same delta as the General
  select popovers; no scrim/focus model here).
- Popover paint is the local popover token, not
  v1's glass Select card; menu is not
  item-aligned over the trigger.
- Create/settings full model-picker popover,
  multi-computer create target, picked-image
  preview bytes + drag-drop still owed
  (behaviors-r49 §2, unchanged).
- Not release-ready: unsigned, no device test.

## Gates

fmt clean local; ohmyrust audit 0 errors before
and after (warnings pre-existing). New/extended
unit tests: memory search entries surface +
deep-link; scope toggle/highlight clamp/Home/
End/pick commit + noop. Local compile
memory-starved under the swarm (~1G available),
CI is the gate stated plainly: linux success at
`ca88a4d` (run 52091163431, fmt/clippy
`-D warnings`/test/snaps), windows in progress
at report. Seeded `settings-memory-scope` snap
eye-checked: popover over the pane, check +
active wash on About you, clean.
