# r84 requests: question option previews

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`packages/koko-client/src/userInput.ts` `option` /
`questionsFor`, `apps/gpuix/src/requests/Question.tsx`
`readPreview` / `PreviewWell` / split layout). Closes
the "option previews" half of the r82 owed item
"option descriptions/previews" (descriptions landed
r83) — previews were dropped at mapping, so a
question whose options show code/text while focused
painted nothing here.

Fixed (`src/settings.rs` requests sections only):

- `Request` gains `option_previews`, parallel to
  `options` (empty string = no preview; empty on
  every non-question card, seeded rows included, so
  the seeded scene is unchanged and no parity % is
  claimed).
- Mapping is v1 `option` exact in both shapes
  (normalized `questions` and the harness input): an
  object option's string `preview` rides its row
  only when it has non-whitespace text (kept
  untrimmed), a bare-string option has none, a
  non-string preview reads empty. The Decline row's
  slot stays empty.
- Painting is v1 `PreviewWell` shaped: the cursor
  row's preview shows beside the rows when the card
  is at least 640 wide (list bleeds start-only, gap
  12, pane grow 1.05, 4–12 code lines tall,
  scrolling, "No preview" when the cursor row has
  none), else under the cursor row on its text
  column (ml 42 in the bled list = 34 from the card
  content edge, mr 8, mt 2, mb 6), clamped to six
  lines behind "Show all N lines" / "Show less"
  (click or ⌘E, `request_preview_expanded_for`
  keyed by request id; expanded caps at 220 and
  scrolls). One fenced block reads as code
  (`read_preview`, v1 `readPreview`): mono 11.5/17,
  pad-right 40, fence language labelled top-right
  tertiary 11/16 weight 500; anything else is prose
  12.5/18. Well shell radius 8, pad 10/12, 8
  vertical, same fill/border tokens as the content
  well.
- Honest limit: v1 renders the preview as Markdown
  (prose 12.5/18, code highlighted 11.5/17); this
  card has no Markdown renderer yet, so the source
  text paints at v1's sizes without Markdown
  styling/highlighting. Named owed below, not
  dressed as done.

Tests: new `question_option_previews_ride_their_rows`
(normalized kept-untrimmed/whitespace-only/non-string,
harness bare-string + fenced, parallel Decline slot,
non-question card carrying none) and
`read_preview_splits_fence_from_prose` (backtick
fence with info words, tilde fence, prose trim,
unclosed fence as prose).

Verification: see commit history on the branch —
scoped fmt/clippy/test results recorded there and in
the lane report; nothing claimed beyond what ran.

Still owed, named plainly (carried from r83):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those
cards are not row cards here yet), the question
card's fuller v1 shape (multi-question steps/review,
multi-select Space toggling with an explicit Send,
free-row field open/close beside a picked option,
attachments in the payload), Markdown rendering +
syntax highlighting inside the preview well, and the
glass-material well fill (v1 `rgba(0,0,0,0.16)` under
glass; the card paints solid popover in every
material here).
Not release-ready: unsigned, no device test.
