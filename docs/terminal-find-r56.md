# Terminal/find r56 (find step searches unsearched criteria)

Lane `feat/terminal-r56` off origin/main `bf2682a`
(r55 merged; find 95.555, terminal 95.75 vs koko
`a29d4c6` at r54). V1 judge `find/{store,model,
FindBar,useFindJump,jump,mark,keys}.ts(x)` and
`terminal/Terminal.tsx` read as text at `a29d4c6`
via gh api. R55's busy-guarded create / created
fit / reduced-motion blink / reading-row first
jump not redone.

## Audit

- Find step: v1 `stepFind` — no criteria steps
  nothing; criteria whose key differs from
  `searchedKey`, or a failed search, search now
  (debounce cleared) and publish no target.
  Rune's `step_find` stepped whatever page
  `Load::data()` held: typing a new query and
  pressing Enter/⌘G inside the 120 ms debounce
  (or while the new search was in flight, or
  after a failure kept the old page painted)
  walked the stale hits and revealed the old
  target. Callers also revealed unconditionally,
  so a paging step re-scrolled the previous match.
- Find bar: v1 prev/next are `disabled` with no
  searched hits; Rune only dimmed them, presses
  still stepped/queued. V1 date fields close the
  bar on Escape (`DateField onEscape`); Rune's
  date inputs had no Escape handling.
- Already-in-view no-scroll (r55 owed) rechecked:
  Rune still has no unless-visible anchored
  placement (`scroll_key_center_at` always
  places; `scroll_center_unless_visible_in`
  centres, not third-down), and no synchronous
  highlight bounds — still owed, not faked with
  turn-visibility approximation.
- Terminal scrollback find rechecked against
  `Terminal.tsx find()`: keystroke-from-top,
  wrap, Line N/No match, Escape/Close focus,
  Enter forward — already match.

## Landed

- `step_find` returns whether a new match landed
  and owes a reveal. No criteria: nothing. Criteria
  unsearched or search failed: search now past the
  debounce (failed retries despite its settled key),
  no step, no reveal. Criteria already searching:
  wait for the settle's first jump instead of
  walking the previous page (v1 re-sends the same
  search; Rune's in-flight one lands identically —
  named deviation, no duplicate daemon call; a
  step during a search-jump probe likewise waits
  instead of superseding the probe). Seeded scene
  (no thread) still steps the local fold, including
  after editing the seeded query. Paging/prepend/
  replace steps queue and reveal on settle only.
- All five step callers (Enter, ⇧Enter, prev, next,
  ⌘G/⇧⌘G) reveal only on a landed step.
- Prev/next buttons carry real `disabled` state
  with no searched hits (v1 `disabled={!hits.length}`),
  ink unchanged.
- Date fields: Escape closes the bar (reader
  position restore rides `close_find`, as v1).
- Test `find_step_searches_unsearched_criteria_
  instead_of_stale_page`: debounce-window Enter
  queues the new query with index/target unmoved,
  in-flight step neither steps nor duplicates,
  failed search retries on step, no criteria
  queues nothing.

## Measured

Behaviour slice; seeded find/terminal paint
unchanged by construction (disabled ink already
dimmed, no layout change), no parity gain claimed.
Gate evidence in the lane report / port-map row.

## Left (named, not hidden)

- Find already-in-view no-scroll: needs an
  unless-visible anchored placement or highlight
  bounds in Rune (above).
- Folded code-block expansion, reasoning/tool
  raw-text painting, older-history paging seam,
  result-row keyboard focus (v1 tabIndex rows).
- Agent menu machine submenu + dock rows
  (other lanes).
- Not release-ready: unsigned, no device test.
