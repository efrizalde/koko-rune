# mach r53 — merged tasks federation ("Tasks of all machines")

Base `origin/main` 4ac3d56 (r52 merge; federation merged
lists landed there). Judge re-verified at lane start: koko
main still `7d6028d` (v0.5.1) = pin = refs = bundled
kokod. No chase owed. v1 read as text at that sha:
`apps/gpuix/src/machines/federated.ts`,
`apps/gpuix/src/tasks/store.ts` (`refreshTasks`,
`setAllMachines`, `updateTask`, `deleteTasks`),
`apps/gpuix/src/tasks/TasksPage.tsx` (DisplayMenu item,
`tasks-federation-footer`),
`packages/koko-client/src/types.ts` (`MACHINE_ALL`,
`Federation`), `packages/koko-client/src/sharedState.ts`
(`footerOf`/`federationFooter`/`SKIP_WORDS`).

## Audit (candidates vs tree at 4ac3d56)

- Borrow opener: borrow flow already wired in
  `features.rs` (`start_borrow`/`borrow_pick`); opener
  depth still owed, not this lane.
- Clipboard-auto: landed r41, explicit send/paste r42.
  Not owed.
- Update-all: `network.update_all` wired; update-run
  phases/retry/persist still owed.
- SSH-add: dialog + key-only probe wired; install/start/
  pair bootstrap legs still owed, named on success.
- Tailscale opener: Get Tailscale opens the download URL,
  What is this? explainer paints. Not owed.
- Per-machine scoping: merged threads/projects landed
  r51/r52; merged tasks/notes (`machine: "all"`) still
  owed whole. **This lane takes tasks** (notes separate).

## Slice

- `machines_rpc`: `Federation` model + `parse_federation`
  (padded machine ids and blank item ids drop),
  `federation_owners` (v1 `recordFederation`: non-self
  sections only), `federation_footer` (v1 `footerOf`:
  daemon text wins, else skipped rows in v1's words —
  "satyamas offline; its tasks are not included.").
- Tasks page Display row gains "Tasks of all machines"
  (`task-all-machines`, checked while on), only with more
  than one machine (v1 DisplayMenu gate). Toggle persists
  device-locally (`allMachines` beside `showHints` in
  `task-prefs.json`; v1 `koko.tasks.allMachines`), closes
  the open task and clears the selection (v1
  `setAllMachines`), and re-reads the list. A stored
  on-pref folds on the first list answer and re-reads
  merged once (the connect read goes out local; v1 reads
  the pref before its first refresh).
- Daemon client: merged read is
  `tasks.items.list {machine: "all"}` when the toggle is
  on and more than one machine is known (unknown
  membership still asks merged — the toggle only paints
  with two machines and a lone daemon answers its own
  section). Owners from the federation block are held in
  the client; a local-only read clears them. The footer
  settles with the rows and paints above the list
  (`tasks-federation-footer`, 12/18 tertiary, v1 pads)
  only while all-machines is on.
- Write routing (v1 `ownerClient`): update/delete/
  restore of another machine's task go to its owner over
  the existing relay (`remote_call`); local tasks and
  creates stay local. Send/follow-up/send-batch on a
  foreign task refuse by machine name ("This task lives
  on {name}; sending it to an agent from here isn't
  wired yet.") — its id is never sent to the local
  daemon. An unreachable owner settles as the relay's
  named "could not reach" failure, session stands.

Deviations/owed: merged notes (`notes.list
{machine: "all"}` + owner routing) still owed; pinned
foreign tasks (`pinForeignOwner`, opened from a foreign
thread) not modelled; foreign task project names resolve
against local projects only (unknown paints "Global");
send/follow-up routing to the owner (composer picks are
this machine's) refused above; borrow-opener depth,
update-run phases/retry/persist, SSH bootstrap legs,
MachinesFooter, glyph persistence/tooltip, remote thread
open routing, second-machine device verification (zero)
still owed. Seeded scenes unchanged by construction
(toggle needs two machines, footer needs a merged
answer), no Δ8 claimed. Not release-ready: unsigned, no
device test.

Tests: `federation_parse_owners_and_footer_match_v1`
(machines_rpc), `foreign_tasks_route_to_owner_and_refuse_send`
(daemon routing), `all_machines_toggle_clears_open_and_queues_merged_read`
(rest toggle/footer fold). Gate run with a temp
`KOKO_RUNE_HOME` (CI does the same) so the live toggle
test persists nowhere real.
