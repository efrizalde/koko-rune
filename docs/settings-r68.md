# Settings r68 — full search index + agent-page landing

Lane `feat/r68-settings`, base `origin/main` `ff431ce`
(judge koko `4dcaca7` v0.5.8). Not Settings>Projects
(r67 lane). Evidence: `parity/r4/reference-4dcaca7/
settings-{general,appearance,agents,accounts}-{dark,
light}-1280x820.png`, `parity/v052/reference-4dcaca7/
settings-storage-*.png`, `docs/refs-4dcaca7.md`, and
v1 `apps/gpuix/src/settings/sections.ts` at `4dcaca7`
read as text via gh api.

## Comparison (v1 judge)

- The five 4dcaca7 settings frames are pixel-identical
  to their `reference-44e1640` counterparts (Δ8 diff:
  0 px each), and Rune's committed snaps already match
  their copy/layout; no paint gap was chased blind.
- The concrete behavior gap is the search index:
  Rune indexed 38 entries (theme studio, Memory,
  title-agent, storage worktrees, Muse, Projects)
  against v1's 84 sections + 63 controls. Queries
  like "quiet hours", "vacuum", "goose", "release
  history" or "default permissions" surfaced nothing
  (or only a tab-label match), where v1 lands on the
  section/control. The stale comment in the code
  named this: "the full v1 index for the other tabs
  is still owed".
- Deep links into Agent providers always landed on
  the Agents page (`agent_page = 0`), even for
  Behavior/Coordinator/Updates/Models sections.

## Ported

- The remaining 112 v1 entries (sections, then
  controls, v1 order; Projects already landed in
  r67, duplicates skipped) with titles/keywords
  verbatim from `sections.ts` at 4dcaca7, tab-mapped
  to Rune's tab order. `title-agent` keywords aligned
  to the v1 control entry.
- `agent_page_for(section)`: OMP profiles / image /
  audio support -> Models, delegation / compaction /
  questions -> Behavior, coordinator sections ->
  Coordinator, agent updates -> Updates, else Agents;
  `open_section` uses it (Appearance/Projects already
  mapped their sub-pages).
- Test `full_search_index_lands_on_holding_pages`
  pins exact-title hits, keyword-only tab surfacing
  ("vacuum" -> Storage, "goose" -> Agent providers)
  and the five agent-page landings.

## Left (named, not hidden)

- Ranked result rows (v1 `searchSettings`:
  tab/section/control results, limit 16, scroll +
  tint + focus on the row) — Rune still filters the
  tab list and deep-links to the tab/sub-page only.
- Remaining cycle-on-press selects: schedule editor,
  pairing expiry (popover anchor inside the pair
  dialog unpinned without a snap).
- Coordinator defaults pane itself is still the
  honest not-ported row; its search entries now land
  on that page.
- Not release-ready: unsigned, no device test.
