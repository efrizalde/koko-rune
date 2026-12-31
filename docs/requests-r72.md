# r72 requests: NotesWell checklist clamp

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/Card.tsx` `NotesWell`/`Well`/`useCardTokens`,
`packages/koko-client/src/agentItemTools.ts`
`splitChecklistPreview`, `requests/model.ts` notes card
well-null). Closes the r71 owed item "NotesWell
checklist clamp".

Fixed (`src/settings.rs` requests sections only):

- `split_checklist_preview` ports v1
  `splitChecklistPreview` 1:1: `-`/`*`/`+` `[ ]`/`[x]`/
  `[X]` lines (no indent) leave the prose, except inside
  a ``` / ~~~ fence (fence lines stay in the prose);
  prose trimmed, item text trimmed, `x`/`X` checked.
  Was: the whole preview painted as one plain label.
- Notes well paints as v1 `NotesWell`: well indented
  34 under the title, gap 2, prose 12/17.4 in arg ink
  (0.8) clamped to 3 lines (`max_lines(3)`, v1
  `lineClamp: 3`), at most 5 checklist items — 12px
  checkbox radius 3.5, rim/fill ink 0.3 when checked,
  gap 9, label 12.5/19 truncated, first item 4 below
  the prose — then "N more criterion/criteria" 12/17
  secondary at paddingLeft 21. No ExpandLink / cmd-E
  (v1 `wellExpandable` notes = false, already so).
- Empty notes preview paints no well (v1 model
  `well: notes.preview ? … : null`); was: an empty well
  when the card had no meta line.

Tests: `notes_well_checklist_matches_v1` covers prose/
item split, checked marks, indented and `[o]` lines
staying prose, backtick and tilde fences, trimming,
empty preview, and the 7-item count behind the 5 clamp.
Verification actually run: `cargo fmt` on the touched
file; the pure split function plus its test extracted
and run standalone with rustc (passed).
`cargo check --tests -j 1` (reusing the r71-requests
target dir) was killed after ~13m still compiling
under 12-lane CPU starvation with no output, so
in-crate test/clippy is left to CI, stated plainly —
not run to completion locally. Seeded requests scene unchanged (no seeded
notes card); no parity % claimed. Not release-ready:
unsigned, no device test.

Still owed, named plainly: StatusRow / sending /
cancelling states (incl. the send/cancel claim lock and
its error line), AccountCards / Activity / PlanStrip /
ScheduleCard / TypingHint / VisualAnswer surfaces,
question-card digit/Return routing for custom-answer
cards, decline note for summoned sign-in/permission/SSH
cards (choices.tsx; those cards are not row cards here
yet). Base clippy at `ea26ffd` unverified/possibly red
(r68-merge heads failed linux clippy); any base errors
outside this slice found by CI belong to that backlog,
not hidden here.
