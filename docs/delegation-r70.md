# r70 delegation summoned-card waiting lines (judge koko 4dcaca7 v0.5.8)

Base `83b0844`. v1 read at `4dcaca7` via `gh api`:
desktop `shell/waitingLine.ts` + `waitingLine.test.ts`,
client `pickRequest.ts`, `requestCards.ts`
(`loginRequestInput`/`promptRequestInput`/
`permissionRequestInput`/`passwordPurpose`/
`permissionPane`), `secretRequest.ts`, `provision.ts`
(`provisionCardInput`), `visualAnswer.ts`
(`visualAnswerInput`), `userInput.ts` (`isUserInput`),
tool-name constants in `types.ts`. Closes the r69 owed
item: summoned-card waiting lines fell back to the
approval summary, so a delegated child's summoned card
named neither child nor card.

## Fixed

- **Summoned lines** (`src/agent_toasts.rs`
  `summoned_line`, called from `blocked_body` only for
  `approval_requested`, as v1 routes `waitingLine` vs
  `questionLine`): visual ("waiting for your choice in
  “…”"), pick (point / point to something), login
  (sign in to service, CLI fallback), askpass
  (`passwordPurpose`: confirm = host-key trust; sudo /
  SSH passphrase / git / web password / web code /
  other, host fallbacks verbatim), permission (pane
  verb table, unknown panes read as words, "This app"
  fallback), secret (label, env-key fallback; the
  value never rides the toast), provision (add project
  to target). Each arm keeps its v1 decoder's rejection
  gate (known pick kind, named CLI/pane/env key,
  string visual id+title, plan naming its project), so
  malformed input falls through to the approval
  summary instead of a half-named card. One guard
  beyond v1: provision also requires `plan.target.name`
  to be a string (v1 would throw reading it).
- **Delegated naming comes free**: r69 already passes
  the child's name as `agent`, so a delegated child's
  summoned card now reads "Parser audit is waiting for
  …" under the root thread's toast title, exactly v1.
- **Question tools as approvals**: `blocked_body` now
  reads the question line for v1's full `isUserInput`
  list (`request_user_input`, `opencode_question`,
  `cursor_ask_question`, `mcp_elicitation`, `ui_*`),
  not only `AskUserQuestion`.
- Test: `summoned_cards_say_what_they_wait_for` —
  v1's `waitingLine.test.ts` fixtures verbatim, the
  provision arm, delegated-child naming, decoder
  rejection fallthrough, question-tool arm.

## Verification

- `cargo fmt` applied to the touched file; targeted
  test / clippy gated via CI on the pushed branch
  (queued at push), not run locally (no warm target
  dir, 1.5 shared CPUs, 12 lanes).
  No parity number claimed; no seeded scene covers
  these states. Not release-ready: unsigned, no
  device test.

## Owed

- Warning-notice paint for the waiting-to-start line
  (r68; transcript lane).
- Problem-row fix buttons (r67).
- The plain-approval fallback still trims the summary
  and substitutes the tool name when empty; v1 prints
  `Needs approval: {summary}` verbatim.
