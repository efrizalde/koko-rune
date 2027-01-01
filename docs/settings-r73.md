# Settings r73 — Coordinator per-role model rows

Lane `feat/r73-settings`, base `origin/main` `8e90eed`
(judge koko `4dcaca7` v0.5.8 = pin). Owed item from
`docs/settings-r72.md`: "Per-role model rows
(`role_defaults`) and the `Tools the Coordinator may
use` MCP section … on the Coordinator page …; the
models row still paints 'Not ported yet'."

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/primary.tsx` at
  `4dcaca7` (read as text via gh api): under
  "Models for each kind of work" (a header row, no
  control) one `RoleRow` per `COORDINATOR_ROLES`
  (Research / Implementation / Review / Design /
  Test). Each row is a stacked column (gap 6): an
  agent select ("" = "Same as the Coordinator", then
  available providers by display name), a model
  select once a listed agent is chosen ("" =
  "Default model", then its models), and an effort
  select when that agent reports `supported_efforts`
  ("" = "Default effort"). An agent pick replaces
  the whole entry (`{provider: {kind, instance:
  'default'}}`, or null to clear); model/effort
  picks spread the entry with the field set or null.
- v1 `packages/koko-client/src/coordinatorSettings.ts`
  at `4dcaca7`: `withGlobalRoleDefault` cleans the
  entry (`cleanRoleDefault`: empty fields dropped,
  model/effort trimmed, instance defaults) and
  writes `orchestration.role_defaults` with the role
  set or deleted; the object itself stays.
- v1 `packages/koko-client/src/unifiedProviders.ts`
  at `4dcaca7`: `selectableProviders` hides Cursor
  when Grok Build is listed, unless Cursor is the
  saved choice or works while Grok Build does not.
- The port painted "Not ported yet" for all of it;
  no `role_defaults` field was read or written.

## Ported

- State `role_defaults: [Option<RoleDefault>; 5]`
  in `src/settings.rs` (`COORDINATOR_ROLES` order),
  read in `apply_doc` from
  `orchestration.role_defaults.*` cleaned as v1
  cleans (model/effort-only entries kept, empty and
  unknown roles read as no default), written nested
  by `apply_patch_to_doc` (`role_defaults.<role>`
  patch carrying the cleaned entry as JSON, empty
  clears; siblings and the `role_defaults` object
  kept, no orchestration object writes nothing, the
  r71/r72 precedent).
- The Coordinator page paints the header row plus
  the five role rows with v1 copy and stacking;
  agent/model/effort are dynamic select popovers
  (`SelectMenu::RoleAgent` / `RoleModel` /
  `RoleEffort`, target = role) over the live
  `providers.list` catalog with the
  `selectableProviders` Cursor rule. A saved
  kind/model/effort the catalog no longer lists
  paints raw (v1 Select value fallback), and picks
  compare values rather than the highlighted index
  so picking the default row still clears it.
  Autonomy/workspace popover centres now include
  the role rows' stacked pitch.
- Test `role_defaults_read_pick_and_patch` pins
  built-ins, doc read with cleaning (trim, instance
  kept, model-only kept, empty/unknown dropped),
  agent pick resetting model/effort, model/effort
  picks keeping the agent, same-value pick patching
  nothing, and clearing keeping siblings.

## Left (named, not hidden)

- The `Tools the Coordinator may use` MCP section
  (`coordinator_mcp_servers` settings +
  `providers.list` catalog field): the catalog
  decode in `src/daemon.rs` drops
  `coordinator_mcp_servers`, so that section needs
  a daemon-lane decode change first; not painted
  rather than painted dead.
- Re-picking the already-chosen agent keeps its
  model/effort here; v1's pick handler would reset
  them. Same-value picks patch nothing elsewhere in
  this pane, so the seam stays consistent.
- The Delegation NumberFields still lack typed
  entry; arrow-key row focus, landed-row anchor,
  accent folding, cycle-on-press selects — as r72
  left them.
- Not release-ready: unsigned, no device test.

## Gate

- Recorded after the run below; CI is the full
  gate (fmt + clippy `-D warnings` + test + snaps).
