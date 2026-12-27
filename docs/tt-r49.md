# Transcript/terminal r49 (interaction-mode marker vs 7d6028d)

Base `53e4a79` (origin/main, r48 merged). Ref pin
`7d6028d` v0.5.1, read as text at that exact commit
(shallow fetch, not run). Transcript 95.725,
terminal 95.75 surface means at r48 merge
(docs/report-r48-merged.md). Took the §4 owed item
from docs/behaviors-r48.md: transcript
`turn_started.interaction_mode` marker +
`interaction_mode_changed` rendering (r40 owed tail).

## v1 judge (7d6028d)

- `packages/koko-client/src/transcript.ts`:
  history user entries and live `turn_started` carry
  `interaction_mode` onto the user block;
  `interaction_mode_changed` paints no row — it only
  flips the thread record when
  `reason === "plan_approved"` and the thread is
  currently `plan` ("a Plan composer leaves Plan only
  for this server-issued reason, never for an ordinary
  toggle"). Only reason in the type today is
  `plan_approved`.
- `apps/gpuix/src/transcript/bubble.tsx` UserBubble
  footer: when mode is set and not `default`, a
  `Plan`/`Debug` label before the clock, color
  `t.link` (`--color-text-accent`), META size 12,
  weight 500. Footer is in-flow at opacity 0 until
  hover/focus.

## Gap found

Neither half existed: `fold_entries` dropped the
user entry's `interaction_mode`, the user hover
footer painted clock+icons only, and
`interaction_mode_changed` was ignored entirely —
after an approved plan the composer pick stayed on
Plan until some unrelated list refresh re-read the
thread row.

## Change

- `Turn.interaction_mode` (wire word, empty =
  default/absent), folded from the user entry in
  `fold_entries`. Live turns reach the same fold:
  `turn_started` on the open thread marks the
  transcript dirty and the refetch carries the mode,
  so no separate live path is needed (no optimistic
  user turn exists client-side).
- `interaction_marker`: plan→"Plan", debug→"Debug",
  default/absent/unknown→nothing. User hover footer
  paints it before the clock at 12px/500 in
  `accent_fg` (the `--color-text-accent` token), and
  the footer now also shows on hover when only a
  marker exists (no clock). Seeded turns carry no
  mode, so seeded paint is unchanged by construction;
  no Δ8 movement claimed, transcript 95.725 /
  terminal 95.75 stand.
- Daemon `Event::InteractionModeChanged` from the
  wire event; `State::apply` flips thread rows and
  the open composer pick through
  `plan_approved_flip`, guarded exactly like v1
  (only from Plan, only `plan_approved`). No
  transcript row, matching v1.

## Tests / gate

- Unit: fold carries plan/debug/default/absent/
  unknown → marker Some/Some/None/None/None;
  `plan_approved_flip` guard matrix (from-plan only,
  reason only).
- ohmyrust audit --changed: 0 errors (6 pre-existing
  large-file/clone-density warnings on the three
  touched files).
- CI `52071059272` linux green at `24d6eed` (fmt +
  clippy `-D warnings` + workspace test + snaps;
  windows in progress at record time, no windows
  claim; local cargo sat in the shared-target lock
  queue behind the other r49 lanes, CI is the gate).

## Left (named, not hidden)

- Footer geometry stays the existing hover overlay
  (fixed x548) vs v1's in-flow footer inside the
  bubble column; marker order/ink/size are v1's,
  placement inherits that older deviation. Footer
  actions (edit/share/save/pin) still owed generally.
- Per-turn interaction-mode override UI distinct
  from the persisted pick (§4) still owed; Read
  N images wording and run-summary exclusions
  untouched this lane.
- Not release-ready: unsigned, no device test.
