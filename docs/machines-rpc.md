# Machines pairing daemon wiring (R5)

rust-anything record: v1 `b482d8f` is judge; the wire
shapes below are transcribed from the local v2 sources that
carry v1's protocol (`apps/koko/data/src/settings_ui/
domain_machines.rs` + `machines.rs`, `shell_ui/values.rs`,
`crates/koko-protocol/src/methods.rs`). Pairing RPC is
present — it is `network.*`, not `machines.*`:
`machines.info` is this-machine detail only and nothing
folds it (v2 records the same finding). The bundled kokod
keeps its own identity/data dir/port/token
(docs/bundled-kokod.md); these calls go to whichever daemon
the client already dialled, never v1's `~/.koko`/4173.

## Recorded calls

| Surface | RPC | Params | Answer |
| --- | --- | --- | --- |
| List (connect + page open) | `network.status` | `{}` | `{enabled, members[], found[], tailscale{installed,running}}` |
| Turn network on/off | `network.set_enabled` | `{enabled, only_if_unconfigured:false}` | fresh status |
| Add by code (dialog) | `network.join` | `{code, address}` — both required | fresh status |
| Show a code | `network.code.create` | `{}` | `{code, endpoints[]}`, code works ten minutes |
| Rename | `network.rename` | `{machine_id, name}` | fresh status |
| Pause/resume | `network.pause` | `{machine_id, paused}` | fresh status |
| Remove (confirm) | `network.remove` | `{machine_id, stolen:false, also_remove:true}` | fresh status |
| Add found | `network.add` | `{found_id}` | fresh status |
| Merge found | `network.merge` | `{found_id}` | fresh status |
| Keep reachable | `network.keep_reachable.set` | `{enabled}` | fresh status |

Recorded from v1 `b482d8f` directly (feat/r5-machines-
filter): `apps/gpuix/src/machines/network.ts` (every
action re-reads `network.status` after; the types map in
`packages/koko-client/src/types.ts` answers
`network.keep_reachable.set` / `network.follow_updates.set`
with `NetworkStatus`, `network.doctor {machine_id: null}`
with `DoctorReport {checks[]}`, `outbox.list {}` with
`{items[]}`), `settings/Machines.tsx` (Your network rows:
enabled switch, KeepReachable, keep-network-data via
`updateSettings({network: {...}})`, Check the network /
Run check, Outbox, Updates, Add over SSH opens the
environment dialog — intent/dialog, no RPC of its own),
`settings/machinesModel.ts` (`reachableRow`: null where
the daemon reports no login-item kind; external service
locks the switch), and `sidebar/MachineFilter.tsx` +
`machineFilter.test.ts` (filter semantics below).

Member row: `{machine_id, name, is_self, os, version,
status, paused}`; card detail is
`This computer · {os} · Version {version}` for self,
`{os} · Version {version}` otherwise, parts omitted when
unreported. Status word: offline/away → Offline, paused →
Paused, link → Link down, else Online. Found row:
`{found_id, name, os, version, mergeable}`. Blank/padded/
duplicate ids are dropped, never fired back verbatim.

## Landed (feat/r5-machines)

- `src/machines_rpc.rs`: action/outcome types, wire
  params, status/code parsers (an answer naming no
  `members` list is unreadable, not an empty network).
- `src/daemon.rs`: `network.status` on connect (v1 shell
  fetch), `Command::Machines`/`Event::Machines` echoing the
  action so only its own guard settles; RPC errors settle
  named with the session standing; transport loss mid-
  mutation settles connection-lost, never faked applied.
- `src/rest.rs`: machines pane live — loading
  ("Looking for machines…"), problem over the cached list,
  single-machine note, found-on-tailnet Add/Merge +
  Tailscale notes, enabled card with Show a code (code +
  address + ten-minute line) / Add / Turn off, self rename
  + pause/resume live-only. Add-machine dialog: code +
  address fields, both-required error, Adding… busy,
  failure named inside the dialog, success closes it.
  Mutations single-flight; offline presses drop unsent and
  settle named (no wedged busy guard). Pairing codes never
  enter the intent log.
- Settings > Machines pane (feat/machines-parity): the
  machines surface is the settings tab (nav under System,
  breadcrumb Settings / Machines), not a standalone page;
  `open_machines` (palette, sidebar Manage machines) and
  clicking the tab open it and re-read `network.status`.
  The "Your network" card paints v1's couldn't-find-
  Tailscale row (Get Tailscale pill + wifi glyph) when the
  status says Tailscale is not installed
  (`tailscale_missing`, parsed beside the note), then the
  T/W/L turn-on row with What is this?; enabled swaps in
  Show a code / Add a machine / Turn off in the same row,
  and member cards (rename/pause/remove), single-machine
  line, found-on-tailnet Add/Merge and loading/problem
  lines extend below the card. Missing+off paints the
  card only, as the ref. Seeded machines scenes are that
  missing+off state: Δ8 95.15 light / 94.46 dark vs
  parity/r5/reference-b482d8f/machines-{light,dark}
  (was 64.5/64.8 as a standalone page), judged visually
  side-by-side; remaining delta is mostly the shared
  titlebar/rail/nav glyph set, not the pane.
- Fake-daemon tests: bootstrap status, enable/join/
  show-code/rename/pause/add params + settles, remove RPC
  error settling with the session standing; parser and
  rest fold/single-flight unit tests.

## Filter + pane depth (feat/r5-machines-filter)

- Filter core in `src/machines_rpc.rs`, v1
  `MachineFilter.tsx` semantics exactly, v1 test fixture
  ported: `active_filter_id` (gone machine = all, lone
  machine = no filter), `filter_label` (chosen name else
  "All machines"), `thread_visible` (owner =
  thread `machineId` else local), `project_visible`
  (free chat always; known checkouts where it has one;
  none recorded = local only). Chosen-filter slot:
  `Settings::machine_filter` (v1 nav store), painted as
  the Your-network section accessory label when several
  machines exist.
- Pane depth in `src/settings.rs` (`machines_sections`
  wraps the rest pane): once a live status has landed and
  the settings document reports them, v1's Your-network
  rows paint below the card — "Keep this machine
  reachable when Koko is closed" (document
  `network.keep_reachable` initial, switch queues
  `network.keep_reachable.set`, single-flight drop leaves
  the switch as reported; hidden where the document does
  not report it) and "Keep network data" (on unless
  explicitly off, nested `network.keep_network_data`
  patch through whole-document `settings.update`).
  Seeded missing-Tailscale scene paints neither (no live
  status, no document), so the parity snap is unchanged.

## Filter wiring (feat/r5-machines-wire)

- Menu (`src/rest.rs` `machine_menu`): "All machines"
  (checked when no filter is active) + one row per member
  ("{name} (this computer)" for local, status word
  trailing, checked when it is the filter), writing
  `Settings::machine_filter` (All = `None`, member = id);
  checked state from `active_filter_id`, so a gone
  machine reads as All. Manage/Add/Reconnect stay below
  the separator (v1's menu is filter-only; its
  single-machine row opens Settings > Machines directly —
  not adopted, the menu entries here predate the filter).
  Sidebar trigger label follows v1: chosen machine's
  name, else "All machines" once a live status names
  several, else this machine's name (seeded scenes have
  no live status and keep the ref's "This computer", so
  seeded snaps are unchanged).
- Lists fold through the filter core with the local
  member id: project cards (`project_visible` over
  checkout machines) and their thread rows, Recents, and
  the Activity view (`src/main.rs` sidebar/project_block,
  `src/projects.rs` activity/empty states). A filter
  hiding every project paints "No projects on this
  machine" + an All-machines clear action. Until
  federation lands, a remote filter correctly hides the
  local projects/threads/recents (no checkout or thread
  is owned there yet).
- Daemon rows carry the federation tags:
  `ThreadRow::machine_id` (`None` = local) and
  `ProjectRow::checkout_machines` (`None` = free chat,
  `Some([])` = none recorded/local-only, `Some(ids)` =
  known checkouts), copied into the sidebar
  `Thread`/`Project` in `apply_lists`. Recorded from v1
  b482d8f source directly: the wire has no such fields —
  `Thread`/`Project` in `packages/koko-client/src/
  types.ts` carry no `machine_id`/checkout-machine field.
  `machineId` is client-side: the v1 hub merge
  (`packages/koko-client/src/machineMerge.ts`) tags
  threads from other machines' daemons and knows project
  checkouts from each machine's own `projects.list`
  (`machinesOfProject`, `apps/gpuix/src/state.ts`: "the
  machine the user is at lists as it always did; threads
  of other machines carry `machineId`"). This client
  dials one daemon, so `parse_lists` leaves every thread
  local-owned and every project with no recorded
  checkouts; no wire field was invented. Federation
  (per-machine connections + merge) is what will fill
  the tags.

## Owed, honestly

- Federation itself: per-machine daemon connections and
  the merged view that fills `machine_id`/
  `checkout_machines` with remote rows (v1 hub/merge).
  Until then the filter's remote side is correctly
  empty, and a chosen remote machine shows no local
  rows. Also v1's MachinesFooter ("N machines · N
  offline…") and machine glyphs on remote thread rows
  ride on that.
- Pane depth remainder: clipboard-auto, doctor and outbox and
  update-all (answers are not a status — each needs a new
  `MachineOutcome` arm in rest's exhaustive fold), SSH
  add (v1 opens the environment dialog; no dialog here
  yet); Get Tailscale and What is this? record intents
  only (no URL opener / explainer surface in the app yet).
- Remove "stolen" variant (v1 checkbox in the remove
  dialog, rest-owned; `also_remove` there is the checked
  member id list, not `true`), sidebar machine row name
  from members (hostname stands).
- No device test: pairing against a second real machine is
  unverified; fake-daemon frames are the proof here.

## Follow-updates (feat/r5-setdepth, 2026-12-23)

v1 `settings/Machines.tsx` + `settings/Updates.tsx` +
`machines/network.ts` read at b482d8f:
`network.follow_updates.set {enabled}` answers the fresh
`NetworkStatus` (types map), whose optional
`follow_updates` drives the Updates switch ("Keep all
machines on the same version", disabled while undefined).
Landed: `MachineAction::SetFollowUpdates` wire +
`machines_rpc::follow_updates` status parser + the
Updates section row in `settings::machines_sections`
(live-only, so the seeded missing-Tailscale snap is
unchanged; single-flight optimistic toggle like
keep-reachable once the slot is known).

Seam landed (feat/mach-r34, v1 shape re-verified at
3a8730e `packages/koko-client/src/types.ts`:
`follow_updates?: boolean` on `NetworkStatus`,
`network.follow_updates.set {enabled}` answers it):
`NetworkStatus.follow_updates` parsed in `parse_status`,
copied into `Settings::follow_updates` in main's
`Event::Machines` fold before `apply_machines`, so a
live status reporting it enables the switch and an
absent field (older daemon) keeps v1's disabled state.
Fake-daemon proof: bootstrap status carries it, the
toggle's fresh status carries the new value.
Doctor/outbox/update-all/clipboard-auto/SSH-add remain
owed as recorded above (answers are not a status;
clipboard set answers a MachineCard).

## Doctor + outbox (feat/mach-r36, 2026-12-26)

Doctor (`network.doctor {machine_id: null}`) and outbox
(`outbox.list`/`retry`/`cancel`) landed with their own
`MachineOutcome` arms, v1 row models from
`networkSettings.ts` read at latest koko main `6b5042c`,
live-only pane sections; record in docs/mach-r36.md.
Update-all/SSH-add remain owed as above.

## Clipboard-auto + Get Tailscale (feat/behavB-r41)

`clipboard.status {}` read on pane entry (failure =
off, v1 catch) + `network.allow.set {machine_id:
local, capability: "clipboard_auto", allowed}`
toggle (answers MachineCard; switch flips only on
settle) behind v1's "This machine" section, gated
live + more than one machine. Get Tailscale opens
`https://tailscale.com/download` via the OS opener
(was intent-only). Record: docs/behavB-r41.md.
What is this? (NetworkIntro dialog) still intent.
