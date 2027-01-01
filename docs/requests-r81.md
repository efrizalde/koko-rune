# r81 requests: MCP schema elicitation form

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/Question.tsx` `UserInputPanel`
form half + `elicitationContent` + `FormSecretField`,
`packages/koko-client/src/elicitationSecrets.ts`
`isSecretElicitationField`). Closes the r80 owed item
"non-URL `mcp_elicitation` schema forms (multi-field
incl. secret fields; they still map generic here)".

Fixed (`src/settings.rs` requests sections only):

- A non-connector, non-URL `mcp_elicitation` paints
  the schema form instead of "Allow mcp_elicitation?"
  with Allow once / Decline-and-tell: summary (or
  "Input needed") as title, one labelled field per
  `requestedSchema`/`requested_schema` property in
  schema order — label is `title` or the key, with
  ` *` when required and ` (optional)` otherwise —
  then Submit / Decline rows. No content well.
  Submitting sends `{action: "accept", content}`;
  Decline is a plain deny at once, no note field.
  A bare elicitation with no schema fields submits
  accept with empty content, as v1 does. The
  connector elicitation sharing the tool name is
  untouched: its decline still opens the note (the
  plain decline keys on the row kind, not the tool).
- Content typing is v1 `elicitationContent` exact:
  an empty optional field is omitted, a boolean
  reads `v === 'true'`, a number/integer reads JS
  `Number(v)` (empty required is 0, unparseable is
  NaN carried as JSON null), everything else stays
  a string. Plain fields prefill from the schema
  `default` as `String(default)`.
- Secret fields are v1 `isSecretElicitationField`
  exact (string-only, `format: "password"` /
  `writeOnly`, fixed choices plain unless so
  declared, key/title/description naming a
  password/secret/token/API key/credential, bare
  description "token" needing a qualifier): they
  paint masked with a Show/Hide reveal, a schema
  default never prefills one, and the typed values
  clear with the card (landed send or decline; a
  refused send keeps them for the retry, as v1
  keeps its secret ref until success). Values are
  never kept as a question draft.
- Keys: Return in a field (or unengaged, from the
  empty composer) submits, as v1's form Enter;
  digits/arrows stay field text, never a row pick.
  Row adaptation named plainly: v1 paints Submit /
  Decline as hint-row buttons; here they are
  numbered rows like the existing form rows, so
  they are also clickable rows — but the digit keys
  do not reach them while fields stand.
- Seeded rows carry no elicitation, so the seeded
  scene is unchanged; no parity % claimed.

Tests: new `schema_elicitation_form_answers_like_v1`
(labels/required marks, secret detection incl.
"token count" staying plain, secret default
suppressed, plain defaults standing, typed content
with empty-optional omission, values cleared,
digit-stays-text, Return submits, bare-schema
empty content, plain decline).

Verification: `cargo fmt` clean; three bounded
`cargo test schema_elicitation_form_answers_like_v1`
runs (`CARGO_BUILD_JOBS=1`, 540s each) under 12-lane
contention were still compiling dependencies and
never reached this crate, so compile/test verdict
is left to CI after merge — not claimed green here.

Still owed, named plainly: StatusRow surfaces,
AccountCards / Activity / PlanStrip / ScheduleCard /
TypingHint (typing guard) / VisualAnswer surfaces,
decline note for summoned sign-in/permission/SSH
cards (choices.tsx; those cards are not row cards
here yet), and the question card's fuller v1 shape
(multi-question steps/review, multi-select Space
toggling with an explicit Send, free-row field
open/close beside a picked option, option
descriptions/previews, attachments in the payload).
Not release-ready: unsigned, no device test.
