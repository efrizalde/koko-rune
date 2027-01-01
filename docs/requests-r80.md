# r80 requests: MCP URL elicitation form

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/Question.tsx` `UserInputPanel`,
`packages/koko-client/src/userInput.ts` `isUserInput` /
`connectorApproval`). Closes part of the r79 owed item
"non-connector `mcp_elicitation` forms … still map generic
here": the URL mode.

Fixed (`src/settings.rs` requests sections only):

- `mcp_elicitation` with `input.mode == "url"` paints the
  URL form instead of "Allow mcp_elicitation?" with Allow
  once / Decline-and-tell: summary (or "Input needed") as
  title, a well carrying the URL over "Complete the
  request in your browser, then continue.", then
  "I've finished" / Decline rows. Finishing submits
  `{action: "accept"}` with no content (v1 `send` with
  `isUrl`); Decline is a plain deny at once, no note
  field; Return finishes without engagement, as v1's form
  Enter does. Row adaptation named plainly: v1 paints
  Decline / "I've finished" as hint-row buttons; here
  they are numbered rows like the existing form rows, so
  arrows/digits also reach them.
- The connector elicitation sharing the tool name is
  untouched: its decline still opens the note (the plain
  decline keys on the URL row kind, not the tool).
- Seeded rows carry no elicitation, so the seeded scene
  is unchanged; no parity % claimed.

Tests: new `url_elicitation_answers_like_v1` (title +
fallback, URL well, rows, plain decline, unengaged
Return submitting `{action: "accept"}`).

Verification: `cargo fmt` clean; the targeted test
build was SIGTERM-killed under 12-lane contention and
a 100s `cargo check -p koko-rune` (`CARGO_BUILD_JOBS=1`)
did not reach this crate, so compile/test verdict is
left to CI after merge — not claimed green here.

Still owed, named plainly: StatusRow surfaces,
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint (typing guard) / VisualAnswer surfaces,
decline note for summoned sign-in/permission/SSH
cards (choices.tsx; those cards are not row cards
here yet), non-URL `mcp_elicitation` schema forms
(multi-field incl. secret fields; they still map
generic here), and the question card's fuller v1 shape
(multi-question steps/review, multi-select Space
toggling with an explicit Send, free-row field
open/close beside a picked option, option
descriptions/previews, attachments in the payload).
Not release-ready: unsigned, no device test.
