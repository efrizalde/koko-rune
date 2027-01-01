# r88 delegation daemon-worded subject retry (judge koko 4dcaca7 v0.5.8)

Base `11caac8`. v1 read via `gh api` at `4dcaca7`:
`packages/koko-client/src/problems.ts` (`copyFor`'s
daemon-worded subject arms ahead of the kind switch:
`group_member`, `file_not_responding` and the four
`agent_update_*` subjects paint `retry()` primary with
`copyDetail` secondary; `login_request` paints `retry`
only when the daemon named it, keeping its label, as
`group_member` keeps a daemon `retry` label like
"Copy it (850 MB)"; each arm words its own title/body
fallbacks and paints the hint only through
`plainSentence`, with the plain error as body fallback
on the sign-in-card and agent-update arms),
`turnFailureView` (the generic fold's kind-`internal`
copy override applies whatever subject arm ran — the
button stays, the stopped line replaces the words), and
`apps/gpuix/src/problems/actions.ts` (`retry` available
only with a retry to call — here the r85 resend, gated
on stored parts; a `copy_detail` beside the details
disclosure is filtered). Closes the daemon-worded
subject half of r87's owed generic fold: those turns
painted the daemon's title/hint verbatim and no button.

## Fixed

- **Arm** (`src/transcript.rs`): `subject_retry` names
  the subject arms that paint `retry`; `TurnFailure::fixes`
  paints primary `TryAgain` there when the exact parts
  are stored, none without them. `login_borrow` and the
  Antigravity sign-in subjects still paint no resend.
- **Label**: `fix_label` keeps a daemon-named `retry`
  label on `group_member`/`login_request` as well as
  the titled ACP arm; other retries wear "Try again".
- **Copy**: `view` gains the four subject arms with
  v1's title/body fallbacks, hints through
  `plain_sentence` (now `pub(crate)` in `src/rest.rs`,
  shared touch) instead of verbatim. The kind-`internal`
  stopped-line override now covers subject arms too,
  as v1 — r87 only applied it off those subjects.
- Tests: `problem_fix_arms_match_runnable_v1_actions`
  covers every subject arm with/without stored parts,
  the sign-in card's daemon-`retry` gate, both kept
  labels, jargon-hint and fallback copy, and the
  internal copy override keeping the button.

## Verification

- `cargo fmt --check` on touched files passed;
  `ohmyrust audit`: 0 errors (234 pre-existing
  warnings). Targeted `cargo test` was starved by
  the 12-lane swarm and timed out still compiling
  dependencies — not run to a verdict. CI run
  53195617830 on `252fa16` was queued at final
  push — no green claim yet.
- No parity number claimed; no seeded scene covers
  these subjects. Not release-ready: unsigned, no
  device test.

## Owed

- The rest of the generic fold (other kinds'
  copy/actions: `conflict`, `permission`, `offline`,
  `not_found`, `invalid_input`, `tool_missing`,
  generic `signed_out`/`update_needed`).
- `login_borrow` sign-in-here and the Antigravity
  sign-in subject copy arms.
- ACP named actions other than `retry` (daemon
  `problem.action` ids this app cannot run yet).
- Update agent primary (no agent update sheet);
  Check again leads until it exists.
- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Daemon manual-unread marks (projects lane);
  remote unread marks clear only where the row is
  read (r77/r81).
