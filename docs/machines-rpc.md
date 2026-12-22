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

## Owed, honestly

- Settings Machines pane depth beyond the network card
  (switches for keep-reachable/follow-updates/clipboard,
  doctor, outbox, update-all, SSH add); Get Tailscale and
  What is this? record intents only (no URL opener /
  explainer surface in the app yet).
- Remove "stolen" variant, machine filter actually
  filtering threads (menu still records the filter intent),
  sidebar machine row name from members (hostname stands).
- No device test: pairing against a second real machine is
  unverified; fake-daemon frames are the proof here.
