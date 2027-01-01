# r87 delegation generic internal retry (judge koko 4dcaca7 v0.5.8)

Base `d63e6eb`. v1 read via `gh api` at `4dcaca7`:
`packages/koko-client/src/problems.ts`
(`turnFailureView` falls through to `describeProblem`
for "send your message"; its `internal` arm paints
`retry()` "Try again" primary with `copyDetail`
secondary, and the turn view then overrides title and
body with the stopped line — the daemon's title/hint
never paint), `apps/gpuix/src/problems/props.ts` (a
`copy_detail` beside the details disclosure is
filtered), and `apps/gpuix/src/problems/actions.ts`
(`retry` available only with a retry to call — here
the r85 resend, gated on stored parts). Closes the
generic-fallback `retry` item owed since r85 for the
`internal` arm: those turns painted the daemon's
words and no button.

## Fixed

- **Arm** (`src/transcript.rs`): `generic_internal`
  names the fold's `internal` arm — kind `internal`
  with no daemon-worded subject ahead of v1's switch
  (`login_borrow`, `group_member`, `login_request`,
  `file_not_responding`, the Antigravity sign-in and
  agent-update subjects keep their own arms).
  `TurnFailure::fixes` paints primary `TryAgain`
  there when the exact parts are stored; no stored
  parts paints none, as v1.
- **Copy**: `TurnFailure::view` overrides the
  daemon's title/hint on that arm with
  "{label} stopped before it could answer" and the
  resend/report body, verbatim v1.
- **Label**: `fix_label` now keeps a daemon-named
  `retry` label only on the titled ACP arm v1 passes
  it through on; the generic (and offline) retry
  wears the fixed "Try again".
- Tests: `problem_fix_arms_match_runnable_v1_actions`
  covers the internal arm with/without stored parts,
  a daemon-worded subject keeping its own arm, the
  copy override, and the fixed label.

## Verification

- `cargo fmt` applied; targeted test and CI state
  recorded after the push lands.
- No parity number claimed; no seeded scene covers
  an internal failed turn. Not release-ready:
  unsigned, no device test.

## Owed

- The rest of the generic fold (other kinds'
  copy/actions, daemon-worded subject arms).
- ACP named actions other than `retry` (daemon
  `problem.action` ids this app cannot run yet).
- Update agent primary (no agent update sheet);
  Check again leads until it exists.
- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Daemon manual-unread marks (projects lane);
  remote unread marks clear only where the row is
  read (r77/r81).
