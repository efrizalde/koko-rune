# r82 delegation turn-problem fix buttons (judge koko 4dcaca7 v0.5.8)

Base `2c0b3ae`. v1 read via `gh api` at `4dcaca7`:
`transcript/TurnProblem.tsx` (retry resend,
choose-model unless subagent), `problems/props.ts`
(unavailable action dropped, second leads),
`problems/actions.ts` (`use_another_account` opens
the account sheet for the agent; `choose_model`
opens the thread model picker), `kit/Problem.tsx`
(primary + ghost toggle on one row), and
`packages/koko-client/src/problems.ts`
(`describeTurnFailure` arms). Closes the runnable
half of r81's owed fix-buttons item: the row named
the fix in words but offered no button.

## Fixed

- **Arms** (`src/transcript.rs`): `TurnFailure::fix`
  returns `ProblemFix::AnotherAccount` for
  `permission`/`rate_limit` and for `signed_out`
  naming this thread's tool (v1's secondary, leading
  while sign-in cannot run), gated on the agent
  having sign-in (`features::SIGN_IN_KINDS`, v1
  `useAnotherAccount.available`); and
  `ProblemFix::ChooseModel` for `not_found` naming
  the tool, never on a subagent (read-only) thread.
- **Paint**: kit Button sm primary (h24, px8,
  radius 8, accent tint 0.11/0.16, hover step,
  12/600 accent ink) on the actions row beside the
  Show details ghost toggle, as v1 `ProblemRow`.
  No fix and no detail paints no row; detail-only
  rows are unchanged.
- **Press**: Use another account opens the existing
  account sheet for the thread's provider kind with
  no instance (v1 `showDialog({kind:'account',
  provider})`); Choose another model opens the
  composer model picker (`picker_open`, closing the
  permission/interaction menus, as the model chip).
- Test: `problem_fix_arms_match_runnable_v1_actions`
  covers both account arms, the no-sign-in agent,
  a signed-out subject naming another tool, the
  model arm and its subagent gate, and the arms
  that paint no button.

## Verification

- `rustfmt --edition 2024` on the touched file;
  `ohmyrust audit --changed`: 0 errors.
- CI on the pushed branch (runs 53132059143,
  53133008079, linux): `cargo fmt --check` passed;
  `cargo clippy --workspace --all-targets` failed
  only on pre-existing breakage in base `2c0b3ae`
  (`src/projects.rs` tests call `settled_grouped` /
  `snoozed_grouped` with 4 of 5 arguments — 6
  errors, none in this lane's files, so this
  crate's code including the new test type-checked
  as far as rustc reports). Local `cargo test` hit
  disk quota compiling rune-gpu under 12 lanes and
  its target dir was removed; lean on CI once the
  projects test breakage lands fixed on main.
- No parity number claimed; no seeded scene covers
  a failed turn. Not release-ready: unsigned, no
  device test.

## Owed

- Sign in (needs the thread's provider instance
  decoded; until then it would add an account, not
  re-sign the running one), Try again resend
  (exact parts not stored), Check again / Update
  agent (no agent update sheet), offline Try again
  (same resend gap). Each paints no button rather
  than a wrong one, per v1 `problemProps`.
- The copy button's 1.5s check flip (r81).
- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Daemon manual-unread marks (projects lane);
  remote unread marks clear only where the row is
  read (r77/r81).
