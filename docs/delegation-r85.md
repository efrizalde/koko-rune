# r85 delegation turn-problem Try again resend (judge koko 4dcaca7 v0.5.8)

Base `6a8738a`. v1 read via `gh api` at `4dcaca7`:
`transcript/TurnProblem.tsx` (`retry` is `resend`:
`threads.send` with the same parts as a new message,
fire-and-forget, passed only when `parts?.length`),
`transcript/Turn.tsx` (parts are
`group.user.message.parts`), `problems/actions.ts`
(`retry` renders no button without a retry to call),
`problems/props.ts` (an action that cannot run is
left out and the second then leads), and
`packages/koko-client/src/problems.ts`
(`describeTurnFailure`: offline `network` /
`network_edge` primary `retry` "Try again";
`update_needed` primary `update_agent`, secondary
`retry` "Check again"). Closes the owed Try again /
offline Try again / Check again items from
r82-r84: the exact parts were never stored, so those
arms painted no button.

## Fixed

- **Store** (`src/transcript.rs`): `Turn.user_parts`
  keeps the user entry's exact wire parts in
  `fold_entries`, attachment parts included; seeded
  and continuation turns stay empty.
- **Arms**: `TurnFailure::fixes` takes `can_resend`
  (stored parts + a live thread id). Offline
  `network`/`network_edge` paint primary
  `TryAgain`; `update_needed` naming this thread's
  tool paints secondary `CheckAgain`, which leads
  while Update agent cannot run here. No stored
  parts paints neither, as v1.
- **Press**: resends the parts verbatim via
  `threads.send` as a new message (shared touch:
  `Delivery::Resend` in `src/daemon.rs`, whose
  `send_call` omits `message_id` and `pal_mentions`
  exactly as v1 `resend` names neither). The settle
  is swallowed in `src/main.rs` (shared touch): a
  refusal names nothing and success arrives as
  thread events, so the composer's draft, busy
  state, and error line are never cleared by a
  resend settle — it rides `send_order` so it also
  cannot consume a composer send's settle.
- Tests: `problem_fix_arms_match_runnable_v1_actions`
  covers both offline arms, the no-parts gate,
  Check again leading, its no-parts and
  other-tool gates, labels, and the fold keeping
  parts verbatim; `parse_providers_and_send_shapes`
  covers the resend wire shape.

## Verification

- `ohmyrust audit --changed`: 0 errors.
- CI run 53168127253 (linux): `cargo fmt --check`,
  `cargo clippy --workspace --all-targets
  -- -D warnings`, and `cargo test --workspace`
  all passed (first push failed clippy
  `too_many_arguments`; fixed by bundling the fix
  target). Windows job still running when this
  landed. Local targeted `cargo test` was starved
  by the 12-lane swarm and abandoned for CI.
- No parity number claimed; no seeded scene covers
  a failed turn. Not release-ready: unsigned, no
  device test.

## Owed

- Update agent primary (no agent update sheet);
  Check again leads until it exists.
- Generic-fallback and ACP-arm `retry` buttons
  (v1 `describeProblem` fallback / daemon-named
  `problem.action`): those arms' copy still paints
  the daemon's words here, so no button is painted
  rather than a mismatched one.
- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Daemon manual-unread marks (projects lane);
  remote unread marks clear only where the row is
  read (r77/r81).
