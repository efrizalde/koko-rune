# r83 requests: question option descriptions

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`packages/koko-client/src/userInput.ts` `option` /
`questionsFor`, `apps/gpuix/src/requests/Card.tsx`
`OptionRow`, `Question.tsx` option rows). Closes the
"option descriptions" half of the r82 owed item "option
descriptions/previews" — descriptions were dropped at
mapping, so a question whose options explain themselves
painted bare labels here.

Fixed (`src/settings.rs` requests sections only):

- `Request` gains `option_descriptions`, parallel to
  `options` (empty string = no line; empty on every
  non-question card, seeded rows included, so the
  seeded scene is unchanged and no parity % is claimed).
- Mapping is v1 `option` exact in both shapes
  (normalized `questions` and the harness input): an
  object option's string `description` rides its row,
  a bare-string option has none, a non-string
  description reads empty. The Decline row's slot
  stays empty.
- Painting is v1 `OptionRow` exact: the description
  sits under the label on its text column (digit tile
  24 + gap 10 = 34 inset), 1 below the label, 12/17
  in secondary ink, wrapping; a row carrying one (or
  the open decline note) is `tall`, padding-bottom 8
  instead of 7. The row's accessible label stays the
  option label alone, as in v1.

Tests: new `question_option_descriptions_ride_their_rows`
(normalized descriptions incl. missing and non-string,
harness bare-string + described options, parallel
Decline slot, non-question card carrying none).

Verification: `cargo fmt --all -- --check` clean.
Local clippy/test could not run: the shared disk quota
is exhausted (`Disk quota exceeded (os error 122)`
compiling `libc`, twice, `CARGO_BUILD_JOBS=1`), so
compile/clippy/test verdict is left to CI on the
branch — not claimed green here.

Still owed, named plainly (carried from r82): StatusRow
surfaces, AccountCards / Activity / PlanStrip /
ScheduleCard / TypingHint (typing guard) / VisualAnswer
surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those cards
are not row cards here yet), the question card's fuller
v1 shape (multi-question steps/review, multi-select
Space toggling with an explicit Send, free-row field
open/close beside a picked option, option previews,
attachments in the payload), and the glass-material
well fill (v1 `rgba(0,0,0,0.16)` under glass; the card
paints solid popover in every material here).
Not release-ready: unsigned, no device test.
