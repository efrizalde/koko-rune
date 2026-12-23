# Settings 0.4.0: providers redesign (#1559) + paired devices (#1566)

Recorded from v1 `8e4c057` (`apps/gpuix/src/settings/{SettingsScreen,
agentPages,primary,InstalledAgents,AcpAgents,acpAgentsModel,Compaction,
PairedDevices}.tsx`, `packages/koko-client/src/{types,compaction}.ts`)
via `gh api contents`; delta audit `docs/v1-8e4c057-desktop-delta.md`
#1559/#1566 + rpc-delta (additive only, protocol stays 1).

## Agent providers

- Sub-page segmented header (Agents / Models / Behavior / Coordinator /
  Updates), opens on Agents; no description line. Models keeps OMP
  profiles, Behavior = Delegation + Compaction + Questions, Updates =
  the old Updates section, Coordinator says not-ported plainly.
- Installed agents first, from the live `providers.list` catalog
  (`version` + `binary_path` now parsed): version beside the name,
  status line (Available / Not installed+reason / Disabled for new
  work / Checking…), aligned 28px check action (`harness_updates.run
  {kind}`, hidden for Cursor/custom binaries) + enable switch column
  (`disabled_providers` whole-document patch, hidden until the
  settings document lands), chevron slot fixed at 24 revealing the
  executable path in mono. Empty catalog = "No agent information
  available", never seeded claims.
- Agents you can add: `acp.registry.list {}` on pane entry. Six
  popular (v1 `POPULAR_AGENTS` order) in a 3-column card grid
  (tile, Install, name, publisher, 2-line description), heading
  count from the catalog, search (name/id/description/publisher)
  and "Show all N agents" switch to the full list, "Show popular
  agents" back. Install asks first (inline confirm), then
  `acp.agents.install {registry_id}`, re-reads registry + providers.
  Older daemon (method unknown) = v1 "Update Koko on this machine to
  add more agents" row; other failures name the error with Try again.
  Added-agent rows / keys / own-command panels are not ported.
- Compaction (Behavior): idle select, aligned per-agent rows
  (Agent | Auto-compact at 140 | Background (Labs) 116) for
  available harnesses in v1's AUTO/BACKGROUND lists, threshold
  choices Default/100K…1M, background switches, token-cost footer
  with "How it works" disclosure, "Start preparing at" when any
  background agent is on. All round-trip `settings.compaction` in
  the whole-document update.

## Paired devices

- "Pair a device" card: explainer + the page's one primary action.
  The pair dialog itself is not ported; pressing says so under the
  card instead of faking a QR code.
- Reach strip: phone glyph, dots, machine badges this-machine-first
  (from the machines list), "Reaches Studio, Laptop and Mini";
  exposure fact from `access.exposure.get {}` re-read every 10s
  (green "From anywhere, over Tailscale" / amber "Only on this
  network"), hidden when the daemon doesn't answer it.
- Your devices: `access.tokens.list {}` polled every 5s while the
  pane is open, bootstrap token hidden, role · last use · expiry
  caption, Revoke (`access.tokens.revoke {token_id}`), Revoke all
  (`{except_self: true}`) when >1 active, revoked behind a
  disclosure, empty ("No devices yet") / loading / offline
  ("Not connected") states, named error line. Offline mutations
  settle named, never faked.

## Scenes

`settings-agents{,-dark}` re-seeded (installed catalog with
versions/paths + 37-agent registry, popular grid);
`settings-devices{,-dark}` new (pair card, reach strip over seeded
machines, two active + one revoked device), added to CI snaps.
No 0.4.0 reference snaps exist yet, so no Δ8 is claimed; judged by
eye against the v1 layout above.
