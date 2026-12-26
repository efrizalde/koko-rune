# Pals transfer (r39 lane PALS TRANSFER)

Base: `origin/main` aa1a9a0 (r38 merged). v1 judge:
koko `6b5042c` v0.5.0 — `pals/transfer/{logic,store,
remote,TransferDialogs,ComputerPals}.tsx` (#248),
plus its mounts in `PalsSection.tsx` /
`PalTitleActions.tsx` / `PalsLayer.tsx`. RPC layer
already landed r36 (`pals_rpc` packages/move types +
45 actions); this lane is the remaining surface +
feed wiring.

## Ported

- Logic (`src/pals_transfer.rs`, v1 `logic.ts` +
  `logic.test.ts` case for case): computer choices /
  filter visibility / selected fallback, empty states
  (nobody vs built-in-only), New Pal label, activity
  age, move targets (ready first, Offline / Update
  Koko there first), package asks/contents, routine
  line (schedules `timing_phrase`), gap/move/update
  summary lines.
- Dialogs (v1 `TransferDialogs.tsx`, mounted once in
  main): Export (480, memory/about-you off unless
  chosen, Save file), Inspect (520, avatar +
  description, It brings / It asks to / Routines off /
  Its first words, installed-version line, Cancel /
  Update {name} when newer / Install or Install a
  copy), Move (480, target rows with reasons, Move
  here, empty-network line). Busy blocks dismiss;
  failures keep the dialog open with the line
  (inspect failure toasts, no sheet yet).
- Store wiring (v1 `store.ts`): Import Pal… picks a
  `.kokopal` (12 MB cap named before read), inspects
  on the selected computer, sheet opens on the
  answer; install opens the new Pal where it landed
  with welcome/routines-off/gap toast; update keeps
  edits (daemon) with applied/kept/routines toast;
  export answers into the native save panel
  (dismissed keeps the dialog, saved closes +
  Exported toast with gap line); move runs
  `pals.move {expected_version}` on the home
  computer, selects the target computer, opens its
  thread when it lands here.
- Multi-computer (v1 `remote.ts` + `ComputerPals.tsx`):
  every online non-local member's `pals.list` is read
  over the existing daemon relay
  (`Command::PalsRemote`), re-read on its
  `pals.changed` (remote notification now carries the
  machine), dropped when it leaves/offlines (selection
  falls back). Computer filter beside the section
  title only while another computer publishes Pals
  (waiting dot, counts / Waiting for you, checked
  row); remote list pinned-then-activity with age /
  waiting mark and row menu (Open / Export… / Move to
  computer… while networked + not built-in); empty
  lines name the computer; New Pal and Import target
  the selected computer (create + avatar-set + open
  run there); remote Pal thread ids join the ordinary
  list filter. Relay connect now posts
  `daemon.info.features` for move-target readiness.
- Entry points: Pal actions menu Export… / Move to
  computer… (v1 `PalTransferItems` order/gates),
  options menu New Pal label follows the filter.
- Seeded scenes: `pals-remote{,-dark}`, `pal-export`,
  `pal-inspect`, `pal-move`.

## Still owed (exact)

- Remote Pal conversation paint: `pals.open` runs on
  its computer and the filter selects it, but the
  transcript/composer for a remote thread is the
  multi-machine chat lane — the notice names it
  ("remote Pal chat isn't in this build yet"), no
  local thread is faked. Same for a move/install
  landing on another computer.
- Card context menu / corner overflow / Shift+F10
  landed in the palsmenu r39 lane (merged same
  round; its Export opens this lane's export
  dialog — one dialog, reconciled at merge).
  Move to computer… entry is still the title-bar
  actions menu / remote overflow only. Drag-drop of a `.kokopal`
  onto the window (v1 store comment) not wired —
  picker only.
- Preset portrait / uploaded avatar bytes in the
  inspect sheet (initial disc / emoji, as r36);
  dialog focus trap/Escape/outside-press and exit
  motion (house dialog precedent).
- Parity % vs 6b5042c refs: no Pals transfer
  reference frame captured yet; seeded scenes
  eye-checked only, no number claimed. Not
  release-ready: unsigned, no device test.

## Gate

CI run 51923636841 (head 1d73e87): linux green —
fmt + clippy `--all-targets -D warnings` + unit tests
480 + 12 passed (transfer logic ported from v1
`logic.test.ts`, export/inspect/install/move settle,
remote feed sync/choices/list fold) + seeded snaps;
`pals-remote{,-dark}`, `pal-export`, `pal-inspect`,
`pal-move` downloaded and eye-checked (filter beside
Pals, waiting dot, age, overflow; dialogs match v1
copy/layout, Install a copy non-primary when newer,
offline move target disabled). ohmyrust audit: no
errors in lane files (1 pre-existing error in
`pals_create.rs` waiver reason; lane file warnings
only: size/clone density).
