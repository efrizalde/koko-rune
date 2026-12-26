# behavB r41 — machines: clipboard-auto + Get Tailscale

Base `origin/main` ef3c807 (r40 merge). Audit §2/§10
(behaviors-left vs v1 6b5042c): Machines Get Tailscale
intent-only; clipboard-auto owed. Both verified still
owed at base (intent press in `rest.rs`, no
`clipboard.status`/`network.allow.set` anywhere).

Record (v1 source, `apps/gpuix/src/machines/clipboard.ts`
+ `settings/Machines.tsx` ClipboardAuto +
`machines/NetworkIntro.tsx`, types map):
- Get Tailscale: `openUrl(TAILSCALE_DOWNLOAD)`,
  `https://tailscale.com/download`.
- ClipboardAuto paints only when machines > 1, section
  "This machine", row "Share clipboard automatically" /
  "Copies you make here appear on your other machines
  that also turned this on. Anything that looks like a
  password or a key is never shared."
- State: `clipboard.status {}` -> `{auto}`; failure
  reads off. Switch disabled while unknown/busy.
- Toggle: `network.allow.set {machine_id: local,
  capability: "clipboard_auto", allowed}` answers a
  MachineCard; switch flips only on success, refusal
  toasts (pane problem line here).

Landed: `MachineAction::ClipboardStatus` /
`SetClipboardAuto` + `MachineOutcome::ClipboardAuto` /
`ClipboardAutoSettled` (machines_rpc), rest fold
(no optimistic flip, silent status failure -> off,
busy flag), pane entry queues the status read,
settings "This machine" section gated live + >1 +
local member, Get Tailscale queues
`rest.open_url_pending` drained in main via
`tx.open_url_then` (failure -> notice). Seeded
missing+off scene unchanged (section live-only,
press-only URL), so parity snaps unaffected.

Tests: machines_rpc wire/parse, rest fold
(unknown->off-on-failure, no optimistic flip, refusal
keeps state, settle flips), fake-daemon frames for
both methods with exact params.

Still owed (machines): What is this? NetworkIntro
dialog (intent stands), BackgroundSync/Balancing
sections, update-all, SSH-add dialog, stolen-remove,
`outbox.changed`/`network.changed` push, federation.
