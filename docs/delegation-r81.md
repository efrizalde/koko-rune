# r81 delegation turn-problem Report a problem (judge koko 4dcaca7 v0.5.8)

Base `2b9ea82`. Latest v1 re-checked at `4dcaca7`
(still main). v1 read via `gh api`:
`transcript/TurnProblem.tsx`, `problems/props.ts`
(`onReport` always set: reporting lives behind the
details), `kit/Problem.tsx` (`useDetails`: ghost
Report a problem inside the detail box, mt4 ml-4),
`problems/report.ts` (`reportProblem`: context, then
the review sheet) and `packages/koko-client/src/
report.ts` (`buildProblemReport`). Closes the report
half of r80's owed detail-box item: the local report
dialog composed crash drafts only, so a failed turn's
"copy the details and report them" had no report path.

## Fixed

- **Draft** (`src/report_dialog.rs`):
  `build_problem_report` is v1's assembly — title
  redacted, whitespace-collapsed, 140 graphemes;
  `**Problem**` kind/subject line with a machine
  subject (offline kind, `machine`, or a known machine
  name) printing `<machine>`, never the name; detail
  redacted, clipped head+tail at 1800 (`clip`, 70%
  head), fenced long enough to hold it; the
  `**This computer**` software/system lines shared
  with the crash draft (`computer_lines`, extracted).
- **Sheet open** (`src/features.rs`):
  `open_problem_report(draft, names)` opens the review
  sheet and queues `diagnostics.unrecognized`, exactly
  the crash path; `report_from_crash` now rides it.
- **Paint** (`src/transcript.rs`): ghost "Report a
  problem" inside the open detail box under the detail
  (mt4, ml-4, same ghost geometry as the toggle). The
  press composes the draft from this row's view
  (kind/subject off the daemon problem, `internal`
  when it named none or an empty kind; headline as
  title; detail verbatim) with `local_context`
  (app version, daemon version when known) and opens
  the sheet. Nothing leaves until the sheet confirms,
  as in v1.
- Test: `problem_draft_redacts_and_names_no_machine`
  mirrors v1 `report.test.ts`'s draft case (path,
  user, machine, email, token all redacted; offline
  machine subject; software/system lines) plus the
  1800 clip keeping head and tail.

## Verification

- `rustfmt --edition 2024` on the touched files;
  `ohmyrust audit --changed`: no errors, no new
  warnings on the added lines (file-level size/clone
  warnings pre-date this lane).
- CI on the pushed branch (run 53126759898, linux):
  `cargo fmt --check`, `cargo clippy --workspace
  --all-targets -- -D warnings` and `cargo test
  --workspace` green — 1124 + 15 passed, 0 failed,
  the new draft test included. (First push failed
  clippy's redundant-clone on the title; fixed by
  moving it. Windows job still running at write-up.)
- No parity number claimed; no seeded scene covers a
  failed turn. Not release-ready: unsigned, no device
  test.

## Owed

- Problem-row fix buttons (r67): Sign in / Use another
  account / Try again resend / Choose another model /
  Update agent per `describeTurnFailure` arm. Blocked
  pieces named: thread provider instance is not decoded
  here (Sign in would open add-account, not re-sign the
  running account), exact resend parts are not stored
  (only the prompt draft text), and there is no agent
  update sheet to open.
- The copy button's 1.5s check flip (v1 `useDetails`
  copied state; needs a timed repaint the row does not
  have yet).
- Warning-notice paint for the waiting-to-start line
  (r68; transcript lane).
- Daemon manual-unread marks
  (`threads.unread.set` with device id + read
  token, projects lane): until then the manual
  mark is this device's local record only, not
  synced, and another device's mark cannot show.
- Remote rows cannot be opened here, so a remote
  unread mark clears only when its row is read
  through whatever surface opens it; the mark
  itself matches v1 (r77).
