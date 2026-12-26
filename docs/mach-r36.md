# Machines doctor + outbox (r36)

rust-anything record: v1 judge read at latest koko main
`6b5042c` (v0.5.0, 2026-12-25; pin/bundled kokod still
`3a8730e` v0.4.6, bump in the parallel pin lane — this
lane does not touch the pin): `settings/Machines.tsx`
(Check the network row + `DoctorResults`, `Outbox`
section), `machines/network.ts` (`doctor`, `loadOutbox`,
`retryOutbox`, `cancelOutbox`), `packages/koko-client/
src/networkSettings.ts` (`doctorRows`, `doctorSummary`,
`outboxRows`, `pendingEditText`) and `types.ts`
(`DoctorReport`/`DoctorCheck`, `OutboxItem`).

## Landed (feat/mach-r36, off main 176bad9)

- `src/machines_rpc.rs`: `MachineAction::Doctor`
  (`network.doctor {machine_id: null}`), `OutboxList`
  (`outbox.list {}`), `OutboxRetry`/`OutboxCancel`
  (`outbox.retry`/`outbox.cancel {id}`); new
  `MachineOutcome` arms `Doctor`/`Outbox`/`OutboxSettled`
  (answers are not a status — the owed seam in
  docs/machines-rpc.md). Parsers reject a missing
  `checks`/`items` list and blank/padded/dupe outbox ids.
  Row models ported from `networkSettings.ts` exactly:
  doctor failures→warnings→passes in daemon order,
  machine-name prefix only where the title lacks it, next
  step hidden on pass, summary wording; outbox kind
  words, detail lines (waiting/tried, sending, expired,
  delivered-with-note, did-not-reach), retry/cancel
  gating, delivered/cancelled filtered as history except
  delivered-with-error, `item_edit` payload folded to the
  recoverable Copy-edit text (payload itself not kept).
- `src/rest.rs`: `doctor_report`/`doctor_busy`/
  `outbox_items`/`outbox_busy` state; fold keeps the last
  report under a refused check (problem line = v1 toast
  substitute), outbox list failure is silent with the
  cache standing (v1 `loadOutbox` catch), retry/cancel
  settle re-reads the list (v1). Single-flight unchanged:
  doctor/retry/cancel are mutations, the list is a silent
  read like Refresh. Pane entry (`open_machines`) queues
  status + outbox list.
- `src/settings.rs`: live-only (seeded missing-Tailscale
  snap unchanged) Outbox section before Updates with
  "{n} waiting" accessory and Copy edit / Retry / Cancel
  buttons (v1 testIds as keys; busy item disables its
  Retry/Cancel; Copy edit writes the clipboard and
  notices "Edit copied"); Your-network section now always
  paints live with the Check the network row (Run check,
  busy-disabled) and the doctor results block below it
  (summary, status dots, next steps), keep-reachable /
  keep-network-data rows unchanged above it. Machines-tab
  click also re-reads the outbox list.
- Tests: wire shapes + parser/row/summary cases in
  `machines_rpc`, fold/busy/silent-list/re-read cases in
  `rest`, fake-daemon doctor/list/retry round-trips in
  `daemon`.

## Owed, honestly

- `outbox.changed` / `network.changed` push following:
  the list re-reads on pane entry and after retry/cancel
  only, no live push (daemon notification plumbing is a
  separate seam).
- Update-all, clipboard-auto, SSH-add environment
  dialog, remove "stolen" variant + `also_remove` list,
  sidebar machine row name from members, MachinesFooter,
  per-machine connections/merged federation lists,
  borrow/setup queue opener: still owed
  (behaviors §9).
- No second-machine/device verification; fake-daemon
  frames are the proof. Not release-ready: unsigned, no
  device test.
