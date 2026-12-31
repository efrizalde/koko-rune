# Settings r71 — Coordinator defaults core rows

Lane `feat/r71-settings`, base `origin/main` `5c0401f`
(judge koko `4dcaca7` v0.5.8 = pin). Owed item from
`docs/settings-r70.md`: "Coordinator defaults pane
itself is still the honest not-ported row."

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/primary.tsx` at
  `4dcaca7` (read as text via gh api): the Coordinator
  page is a `Coordinator defaults` section — "Before
  starting work" select (hint as description),
  "Agents work in" select, "Push and open pull
  requests without asking" switch ("Merging a pull
  request always asks."), then a "Models for each
  kind of work" row with five per-role agent/model/
  effort selects — followed by the `Tools the
  Coordinator may use` MCP section. Writes spread
  `{...orchestration, ...patch}`.
- v1 `packages/koko-client/src/coordinatorSettings.ts`
  at `4dcaca7`: `AUTONOMY_OPTIONS`
  act/propose_large/propose_first with hints,
  `WORKSPACE_OPTIONS` shared/worktree, built-ins
  `propose_large` / `shared` / push off when neither
  project nor Settings sets a field
  (`effectiveCoordinatorSettings`).
- The port painted one not-ported row for the whole
  pane; `orchestration.max_active_children` was the
  only orchestration field read or written.

## Ported

- State `coordinator_autonomy` / `coordinator_workspace`
  / `coordinator_push` in `src/settings.rs`, read in
  `apply_doc` from `orchestration.lead_*` with the
  v1 built-ins for absent/unknown values, written
  nested by `apply_patch_to_doc` (siblings kept; no
  orchestration object writes nothing, the existing
  `max_active_children` precedent).
- The Coordinator page paints the real section:
  autonomy and workspace as dynamic select popovers
  (`SelectMenu::CoordinatorAutonomy` /
  `CoordinatorWorkspace`, same seam as MaxAgents),
  push as a switch row. Copy is v1-exact, including
  the autonomy hint swapping with the value.
- Test `coordinator_defaults_read_pick_and_patch`
  pins built-ins, doc read, unknown-value fallback,
  same-value pick patching nothing, and nested
  workspace/push writes keeping siblings.

## Left (named, not hidden)

- Per-role model rows (Research / Implementation /
  Review / Design / Test agent+model+effort selects,
  `role_defaults`) and the `Tools the Coordinator
  may use` MCP section (`coordinator_mcp_servers` +
  `providers.list` catalog): the models row paints
  "Not ported yet" instead of dead selects.
- Behavior page rows beside Delegation in v1
  (`lead_max_children`, rotation budget, delegation
  depth) are still absent here.
- Arrow-key row focus, landed-row anchor, accent
  folding, cycle-on-press selects (schedule editor,
  pairing expiry) — as r70 left them.
- Not release-ready: unsigned, no device test.

## Gate

- Targeted `cargo fmt` + `CARGO_BUILD_JOBS=2 cargo
  test coordinator_defaults_read_pick_and_patch`
  locally; CI is the full gate (fmt + clippy
  `-D warnings` + test + snaps).
