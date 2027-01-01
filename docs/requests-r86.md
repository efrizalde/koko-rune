# r86 requests: question title/body split

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/Question.tsx` `splitQuestion` /
`plainText` / `QuestionBody`, `packages/koko-client/src/
userInput.ts` `questionsFor` / `questionResponse`).
Next gap after r85's multi-select Send, from the owed
"question card's fuller v1 shape": a live question card
painted the raw Markdown question truncated as its
title and the option labels joined (`A · B`) in the
content well. v1 never paints that well on a question:
the title is the question's first paragraph as plain
text, and the rest is the body under it.

Port (this lane, `src/settings.rs` requests only):

- `split_question` is v1 `splitQuestion` exact: head
  lines until a blank line or a Markdown block line
  (list/heading/quote/table/fence), joined and run
  through `plainText` (code/link/bold/italic unwrapped,
  trimmed); an empty or over-200-char title falls back
  to the trimmed header word or "Question" with the
  whole question as body. Mapping takes `header` from
  the same spec (normalized or harness) and puts the
  split title on the card, the body in `well`.
- The raw question stays the payload/draft key
  (`raw_question`): Claude answers and annotations key
  by the harness's own question text (v1
  `questionResponse` `q.title`), and a declined draft
  keeps it (v1 draft `title`), so the split title is
  paint only. Empty on every non-question card.
- Painting is v1 `QuestionBody` shaped: unboxed body
  at ml 34 / mt 2, 13/19 secondary, capped 220 and
  scrolling, no ExpandLink/⌘E well; the header title
  wraps instead of truncating (v1 `wrap`). Multi-select
  appends "Select all that apply." to the body (v1
  `body`), replacing the separate label under the
  typed field. Seeded scene unchanged (seeded cards
  carry no question tool), so no parity % is claimed.
- Honest limit: v1 renders the body as Markdown
  (13/19, inline code on ink 6%); this card has no
  Markdown renderer yet, so the source text paints at
  v1's size/ink without Markdown styling. Named owed
  below with the preview well's, not dressed as done.

Tests: new `split_question_matches_v1` (plain first
paragraph + body, block-open fallback to header,
over-long fallback, inline Markdown unwrapped) and
mapping assertions that a Markdown question splits
while its Claude payload still keys by the raw text.

Verification: see commit history on the branch —
scoped fmt/test results recorded there and in the lane
report; nothing claimed beyond what ran.

Still owed, named plainly (carried from r85):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those
cards are not row cards here yet), the question
card's fuller v1 shape (multi-question steps/review,
free-row field open/close beside a picked option,
attachments in the payload), Markdown rendering +
syntax highlighting inside the preview well and the
question body, and the glass-material well fill
(v1 `rgba(0,0,0,0.16)` under glass; the card paints
solid popover in every material here).
Not release-ready: unsigned, no device test.
