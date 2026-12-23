# Settings 0.4.1 lane: agents parity, pair dialog, Tools rows/sheets

Recorded from v1 `8e4c057` (agents/paired-devices refs +
`InstalledAgents/AcpAgents/PairedDevices.tsx`,
`environments/Dialogs.tsx`, `pairingAccess.ts`) and
`12f9ba8` Tools delta (`settings/Tools.tsx`,
`toolsModel.ts`, `controls.tsx` Row press) via `gh api
contents`; delta audit `docs/v1-12f9ba8-delta.md`
(deb91ae + 9bf9bb9).

## Agent providers (87.21 → re-measure below)

The drop was seed shape + two real bugs, not layout
(geometry already matched the ref by eye):

- Seed catalog is now the 8e4c057 fakedaemon catalog
  verbatim: eight available agents in daemon order, no
  `version`/`binary_path` (no version text, no chevron).
- `disabled_providers` absent from the settings document
  means switches hidden (v1 `enabled === undefined`); the
  client no longer synthesizes an empty list on doc land.
- ACP gate: `daemon.info.features` now reaches settings;
  without `acp.agents.v1` the pane shows "More agents" +
  the update row and never reads the registry (the ref
  seed's `features: []`); before info lands, nothing
  paints under Installed (v1). Registry grid/list only
  when supported.
- Segmented selected thumb is the accent tint (light
  pale blue, dark lime) with accent-fg label, v1 kit
  Segmented — was popover fill + plain text.
- Installed rows render only the controls that apply
  (check except Cursor/custom/unavailable/disabled;
  switch only when reported) — no reserved slots, so the
  check sits at the card's right padding like the ref.
  Tile dims when unavailable/disabled.
- Agent tiles are v1 AgentTile: white/dark app-icon tile,
  brand marks (claude/codex/cursor/grok/pi vectors from
  v1 assets; opencode/omp/antigravity drawn shapes for
  v1's colour rasters).

Owed: Added-agents section (acp.agents.list rows/panels),
harness-update records (Update now / checked lines),
Cursor SDK action.

## Pair dialog (paired-devices)

"Pair a device" opens the v1 dialog (480, scrim) instead
of the not-ported note:

- Connection group when exposure answers: Reachable over
  Tailscale switch (`access.exposure.set`, mode on
  enable), summary hint, mode segmented + caption when
  modes are supported and Tailscale runs, onboarding
  block (title/body/steps/Check again; the external
  action button is owed — no open-url substrate).
- Access form: role segmented (Viewer/Agent/Operator/
  Admin + hint), elevated-approval switch gating
  operator/admin, expiry select, Create invitation
  (`access.pairing.create` with allow_elevated /
  expires_in_secs only when set).
- Invitation: QR tile (qrcodegen, ECC M, click to zoom
  lightbox), six code digits, single-use expiry (expired
  state + New code), Copy invitation link
  (`koko://pair?url=…&code=…&environment=…`, tx.copy),
  address field with loopback/empty warnings, suggested
  address from endpoints + exposure (pairingAccess port),
  Change access. Masking hides code + device names.
- Paired devices group: active rows + Revoke, Revoke
  all, revoked disclosure with Restore/Delete
  (`access.tokens.restore/delete`), empty caption,
  no-`access_write` caption (scopes from daemon.info).
  Devices/exposure re-read on the page cadence while
  open; a live invitation is recreated when exposure
  changes.
- Seeded scenes `settings-pair{,-dark}`.

Owed: pairing status/approval follow-up
(access.pairing.status), onboarding external links,
expiry clock is the wire HH:MM (no tz conversion yet).

## Tools rows/sheets (12f9ba8 delta)

Real MCP gateway pane replaces the seeded rows:

- `mcp_gateway.get/found` on pane entry; gateway switch
  (`set_enabled`), Servers section with Add server
  accessory (disabled at max_servers, full row copy),
  loading/empty/error rows, Found section
  (loading/empty/error, added filtered out).
- Server rows press to open the sheet (hover fill,
  button role, Edit <name> label); enable switch
  (`save_server` with the daemon's server object) and
  the one fix (Add token / Start now / Try again via
  `mcp_gateway.check`) stay outside the press area.
  Status line + transport/process/scope second line and
  ordering (needs-person, failed, rest) are the
  toolsModel port, including 9bf9bb9 copy ("Use Add
  token…", "press the row to add a default", no fix
  button for variable-only).
- Found rows press to the same sheet prefilled; saving
  sends `found {harness, name}` and `enabled: false`
  (still switched off), Add/Edit buttons gone.
- Sheet (520 right-docked, scrim): name, Command/Web
  address, command/args/cwd/processes/keep-running or
  address, env/header value rows (key/value/secret/
  saved placeholder/remove/add), projects + agents scope
  (segmented + checklists), recent calls
  (`mcp_gateway.operations`, limit 5), problem/error
  lines, Remove with confirm dialog, Cancel/Save
  (Add / Add, switched off). Form validation is
  serverFromForm verbatim (name rules, duplicate keys,
  secret rules, https/local-http rule).
- Seeded scenes `settings-tools{,-dark}`,
  `settings-tools-sheet` (github edit sheet).

Owed: args is a single-line field (v1 textarea),
secret fields are not masked inputs, sheet/dialog
Escape-to-close and focus return.

## Δ8

settings-agents vs reference-8e4c057, local snap
(2560×1640 box-downscaled to 1280×820, xtask compare):
light 93.35, dark 90.11, mean 91.73 (was 87.21).
Eye: rows/tiles/refresh/segmented match the ref;
remaining dark gap is mostly the pre-existing coloured
settings-nav icons (ref mono) plus drawn raster marks
(opencode/omp/antigravity). Pair/tools scenes have no v1 refs yet
(12f9ba8 refs not captured) — judged by eye against the
v1 layout above, no Δ8 claimed.
