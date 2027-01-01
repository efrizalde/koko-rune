# r80 delegation turn-problem Show details (judge koko 4dcaca7 v0.5.8)

Base `16f9f75`. v1 read at `4dcaca7` via `gh api`:
`transcript/TurnProblem.tsx` (problem row, or
`TurnTextProblem` when the daemon named no cause),
`packages/koko-client/src/problems.ts`
(`describeTurnFailure`: `detail = problem.detail ??
failure.error`), `problems/props.ts` (`detail: view.detail
|| undefined`), and `kit/Problem.tsx` (`useDetails`: ghost
Show/Hide details toggle, mono 12/18 detail box, copy
button, Report a problem inside the box). Closes the
details-disclosure half of r67's owed problem-row item:
the row painted headline + body only, so the technical
text the body itself names ("copy the details") was
unreachable here.

## Fixed

- **Detail text** (`src/transcript.rs`):
  `TurnFailure::detail` is v1's `problem.detail ?? error`
  exactly — no problem still names the error, an empty
  problem detail suppresses the fallback instead of
  naming it, empty overall is no disclosure. Parse now
  keeps `detail` verbatim with presence (it was trimmed
  and empty-dropped like the headline fields).
- **Disclosure paint**: ghost Show/Hide details toggle
  with chevron under the body, then the detail box
  (mono 12/18, wrapped, borderLight rim) with a Copy
  details button copying through the clipboard. Open
  state rides `details_open` keyed by content hash, like
  markdown details blocks, so it survives repaints and
  never leaks onto a different failure at the same index.
- Test: detail arms added to
  `fold_names_the_limit_reset_time_in_the_thread`
  (problem detail, verbatim whitespace, empty-detail
  suppression, bare-error fallback).

## Verification

- `rustfmt --edition 2024` on the touched file. CI on
  the pushed branch (run 53111587715, linux):
  `cargo fmt --check` and `cargo clippy --workspace
  --all-targets -- -D warnings` green (first push failed
  clippy's redundant-clone on the toggle key; fixed),
  the extended fold test passes, 1097 passed / 18
  failed — the identical 18 failures as base
  `16f9f75`'s own CI (run 53108328392, 1097/18,
  dock/terminal/settings/paste/projects/rest, other
  lanes' surfaces), so this lane adds no failure.
  Local targeted test compile was killed under 12-lane
  load; CI is the gate. No parity number claimed; no
  seeded scene covers a failed turn. Not
  release-ready: unsigned, no device test.

## Owed

- Problem-row fix buttons (r67): Sign in / Use another
  account / Try again resend / Choose another model /
  Update agent per `describeTurnFailure` arm. Blocked
  pieces named: thread provider instance is not decoded
  here (Sign in would open add-account, not re-sign the
  running account), exact resend parts are not stored
  (only the prompt draft text), and there is no agent
  update sheet to open.
- Report a problem inside the detail box (v1
  `onReport` → `problems/report.ts` draft from the
  ProblemView; the local report dialog composes crash
  drafts only), and the copy button's 1.5s check flip.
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
