# r86 delegation ACP turn-problem retry (judge koko 4dcaca7 v0.5.8)

Base `5829d3a`. v1 read via `gh api` at `4dcaca7`:
`packages/koko-client/src/problems.ts`
(`turnFailureView`: the ACP arm comes first — tool
`acp` with a daemon `problem.title` paints
`problem.action` verbatim, or `retry()` "Try again"
when the daemon named none, secondary `copyDetail`),
`apps/gpuix/src/problems/props.ts` (a `copy_detail`
beside the details disclosure is filtered; an action
that cannot run is left out), and
`apps/gpuix/src/problems/actions.ts` (`retry`
available only with a retry to call — here the r85
resend, gated on stored parts). Closes the ACP half
of r85's owed generic/ACP `retry` item: the ACP copy
already painted the daemon's words 1:1, but no button
ever painted, and a titled ACP `signed_out` wrongly
painted Sign in from the native arm v1 never reaches.

## Fixed

- **Store** (`src/transcript.rs`): `TurnProblem.action`
  keeps the daemon's `problem.action` id + label off
  the entry (shared touch: `src/agent_toasts.rs`
  headline-only construction passes `None`).
- **Arm**: `TurnFailure::fixes` checks the ACP arm
  first, as v1. Daemon-titled ACP with no named
  action, or a named `retry`, paints primary
  `TryAgain` when the exact parts are stored (r85
  resend on press); no stored parts paints none.
  Another named action paints no button rather than
  a wrong one until that action runs here.
- **Label**: `TurnFailure::fix_label` keeps the
  daemon's `retry` label verbatim; other fixes wear
  their v1 labels. Paint passes the words into
  `problem_fix_button`.
- Tests: `problem_fix_arms_match_runnable_v1_actions`
  covers the ACP no-action / named-retry (label kept)
  / other-action / no-parts arms, precedence over
  Sign in, and the wire decode.

## Verification

- `cargo fmt --check` passed; `ohmyrust audit`:
  0 errors (229 pre-existing warnings).
- CI run 53174830013 (first push `0acb93c`): linux
  clippy failed on one elidable lifetime in
  `fix_label`; fixed in `56394ab`. Follow-up CI run
  53176433139 was still queued behind the 12-lane
  swarm at final push, and local targeted
  `cargo test` was starved by the same swarm and
  abandoned for CI — no green claim yet.
- No parity number claimed; no seeded scene covers
  an ACP failed turn. Not release-ready: unsigned,
  no device test.

## Owed

- Generic-fallback `retry` buttons (v1
  `describeProblem` fold): those arms' copy still
  paints the daemon's words here, so no button is
  painted rather than a mismatched one.
- ACP named actions other than `retry` (daemon
  `problem.action` ids this app cannot run yet).
- Update agent primary (no agent update sheet);
  Check again leads until it exists.
- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Daemon manual-unread marks (projects lane);
  remote unread marks clear only where the row is
  read (r77/r81).
