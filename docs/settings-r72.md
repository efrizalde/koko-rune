# Settings r72 — Behavior Delegation rows

Lane `feat/r72-settings`, base `origin/main` `ea26ffd`
(judge koko `4dcaca7` v0.5.8 = pin). Owed item from
`docs/settings-r71.md`: "Behavior page rows beside
Delegation in v1 (`lead_max_children`, rotation
budget, delegation depth) are still absent here."

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/primary.tsx` at
  `4dcaca7` (read as text via gh api): the Behavior
  Delegation section is four rows — "Active agents
  per thread" (NumberField 1..16), "Active agents
  per Coordinator" (NumberField 1..16), "Refresh
  Coordinator context at" (compact select,
  `settings-rotation-budget`), "Delegation depth"
  (NumberField 1..4, unit levels). Writes spread
  `{...orchestration, ...patch}`.
- v1 `packages/koko-client/src/rotation.ts` at
  `4dcaca7`: budget choices 100k / 200k / 400k / Off,
  a value set elsewhere kept before Off labelled by
  `formatTokens`; built-in 200k.
- v1 `crates/koko-protocol/src/model.rs` at
  `4dcaca7`: `OrchestrationSettings::default` is
  `max_active_children` 4, `lead_max_children` 6,
  `max_depth` 2, `rotation_budget_tokens` 200_000;
  the daemon validates children 1..16, depth 1..4,
  budget 0 (off) or at least 50_000.
- The port painted only the per-thread row.

## Ported

- State `lead_max_children` / `max_depth` /
  `rotation_budget_tokens` in `src/settings.rs`,
  built-ins 6 / 2 / 200k, read in `apply_doc` from
  `orchestration.*` clamped to the daemon ranges
  (an out-of-range budget is not adopted), written
  nested by `apply_patch_to_doc` with the same
  ranges enforced and siblings kept.
- The Delegation section paints all four rows in
  v1 order with v1 copy. The NumberFields list
  their range in the dynamic popover, as the
  per-thread row already did
  (`SelectMenu::LeadMaxAgents` / `MaxDepth`); the
  rotation row is a dynamic select
  (`SelectMenu::RotationBudget`) over
  `rotation_budget_choices`, which keeps a custom
  budget before Off with its `format_tokens` label.
  Popover centres follow the Coordinator-page
  anchor arithmetic (30 pad + rows below + half
  the trigger row).
- Test `delegation_rows_read_pick_and_patch` pins
  built-ins, doc read with clamp + custom budget,
  custom-choice placement/label, `format_tokens`
  unit edges, same-value pick patching nothing,
  and nested writes keeping siblings.

## Left (named, not hidden)

- Per-role model rows (`role_defaults`) and the
  `Tools the Coordinator may use` MCP section
  (`coordinator_mcp_servers` + `providers.list`
  catalog) on the Coordinator page, as r71 left
  them; the models row still paints "Not ported
  yet".
- The Delegation rows are popover selects where
  v1 NumberFields also accept typed input; typed
  entry is still owed wherever that seam matters.
- Arrow-key row focus, landed-row anchor, accent
  folding, cycle-on-press selects (schedule editor,
  pairing expiry) — as r71 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt --check` clean locally and in CI.
- CI run 53048864396 (first push): linux clippy
  failed. One error was this lane's
  (`SelectMenu::len` missing the three new
  variants), fixed in the follow-up commit. The
  other five are pre-existing on base `ea26ffd`,
  outside this lane, and block clippy/test until
  their lanes fix them: `src/settings.rs` `.p(8.0)`
  (no such `rune::El` method, untouched line),
  `src/transcript.rs:2069` FnOnce closure,
  `src/projects.rs:1137` lifetime,
  `src/rest.rs:7338` non-exhaustive
  `PaletteCall::KeepOutOfOlder`,
  `src/dock_rpc.rs:4906` partially moved `detail`
  (test target).
- Local `CARGO_BUILD_JOBS=2 cargo test
  delegation_rows_read_pick_and_patch` did not
  finish under 12-lane load (killed at ~37m); the
  base errors above block it regardless. The new
  test is unrun until the base compiles; CI is
  the full gate once it does.
