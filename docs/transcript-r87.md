# Transcript (r87)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Persisted `expandCode` expansion: r86's remaining
list named "persisted `expandCode` expansion"
(owed since r81). In v1, `useFindJump`
(`find/useFindJump.ts` at 4dcaca7) calls
`expandCode` before placing a jump whose active
match sits past a fence's shown first chunk (or
anywhere in a collapsed diff): the opening is
written to the shared row state
(`expanded: true, collapsed: false`), so the fence
stays open after stepping past the match or
closing find, until Show less. The port derived
the opening from the active match at paint time
only (r81), so stepping past the fence — or
closing find — folded it back to the reader's
stored state, losing the reader's place in the
code they had just been taken to.

Ported by writing the opening at jump time, beside
the paint derivation (which stays, covering the
seeded local fold):

- `FindPaint` records the fences a paint opened
  for the active match (`expand_keys`, and
  `uncollapse_keys` for collapsed diffs) in
  `code_block`/`diff_block`, exactly where
  `find_opens` is already decided.
- `transcript::persist_expand_code` dry-paints the
  target turn with the jump's mark — so match
  counting is paint's own, never a second count —
  and writes the recorded keys into
  `State.code_expanded` (`true`) and
  `State.diff_collapsed` (`false`), the same
  content keys the toggles use, so preview
  surfaces read the fence open too (r86).
- Both jump paths persist after the jump lands:
  step/select (`reveal_find` in `rest.rs`) and the
  settled-target reveal drained by the poll
  (`reveal_pending_find` now hands back its target
  and searched query; `main.rs` persists).

No paint changes at rest: without a jump into a
hidden chunk nothing is written, and a written
opening paints exactly as the derived one did, so
seeded parity frames are untouched. One honest
difference remains: the seeded local fold (no
daemon target) still derives only, as it has no
jump write in v1's seeded surface either.

Test: `find_jump_persists_expand_code_like_v1`
(hidden-chunk match opens the fence in reader
state; shown-chunk match writes nothing; collapsed
diff opens expanded + uncollapsed, both written;
unloaded target is a no-op).

## Verification, honestly

- Targeted check/test results are in the lane
  return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  run-in-terminal action, diff full-patch dialog.
- Everything else from r86's remaining list
  stands: TableBlock copy menu, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
