# r83 delegation turn-problem Sign in (judge koko 4dcaca7 v0.5.8)

Base `e45db3e`. v1 read via `gh api` at `4dcaca7`:
`transcript/TurnProblem.tsx` (view built from
`thread.provider.kind` + `thread.provider.instance`),
`packages/koko-client/src/problems.ts`
(`describeTurnFailure` signed-out arm: primary
`sign_in` with `{provider: tool, instance?}`,
secondary `use_another_account`),
`problems/actions.ts` (`signIn` always available;
press opens the account sheet for the kind with the
instance, except Antigravity's own `default` login
and unknown kinds, which land in Settings >
Accounts; `useAnotherAccount` available iff
`providerOf(tool)`), `problems/install.ts`
(`providerOf` map: the nine native kinds),
`kit/Problem.tsx` (flush row: primary Button sm
primary, secondary Button sm secondary, then the
details toggle), `dialogs/Account.tsx` (instance
present signs that account in again, absent adds
one), and `packages/koko-client/src/types.ts`
(`Thread.provider: ProviderInstance {kind,
instance}` on every wire row). Closes r82's owed
Sign in item: the signed-out row led with the
secondary because the thread's provider instance
was never decoded.

## Fixed

- **Decode** (`src/daemon.rs`, `src/main.rs`):
  `ThreadRow.provider_instance` from wire
  `provider.instance` (trimmed, empty when absent),
  carried into `Thread.provider_instance` beside
  `provider_kind`; seed/test rows empty.
- **Arms** (`src/transcript.rs`): `TurnFailure::fixes`
  returns the runnable (primary, secondary) pair as
  v1 `problemProps` resolves them. Signed out naming
  this thread's tool: primary `SignIn`, secondary
  `AnotherAccount` where `providerOf` knows the
  agent (the nine native kinds — widening r82's
  sign-in-kinds gate to v1's actual availability;
  the sheet runs no-sign-in kinds in a terminal).
  Rate limit: `AnotherAccount` alone. Model not
  found: `ChooseModel`, never on a subagent thread.
  Arms that cannot run here paint no button.
- **Paint**: primary kit Button sm primary beside
  the secondary kit Button sm secondary (h24, px8,
  radius 8, wash fill, 12/500) and the Show details
  ghost toggle on one row, as v1 `ProblemRow` flush.
  A lone secondary leads as primary (v1
  `variant={primary ? 'secondary' : 'primary'}`).
- **Paint**: primary kit Button sm primary beside
  the secondary kit Button sm secondary (h24, px8,
  radius 8, wash fill, 12/500) and the Show details
  ghost toggle on one row, as v1 `ProblemRow` flush.
  A lone secondary leads as primary (v1
  `variant={primary ? 'secondary' : 'primary'}`).
- **Press**: Sign in opens the account sheet for
  the thread's kind with its instance (empty
  instance omits it, as v1's falsy instance adds an
  account); Antigravity on `default` and kinds
  `providerOf` does not know land in Settings >
  Accounts (Antigravity preselected), mirroring the
  usage sign-in press. Use another account and
  Choose another model presses are unchanged.
- Test: `problem_fix_arms_match_runnable_v1_actions`
  updated for the pair (signed-out primary +
  secondary, no-sign-in agent still offered both,
  unknown kind primary only, subagent model gate,
  arms painting none); thread-row decode covers
  `provider.instance` beside `provider.kind`.

## Verification

- Pending at first push; filled before final push.

## Owed

- Try again resend (exact parts not stored), Check
  again / Update agent (no agent update sheet),
  offline Try again (same resend gap). Each paints
  no button rather than a wrong one, per v1
  `problemProps`.
- The problem detail copy button's 1.5s check flip
  (r81; other copy buttons got it in transcript
  r82, this row's copy still paints the copy glyph).
- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Daemon manual-unread marks (projects lane);
  remote unread marks clear only where the row is
  read (r77/r81).
