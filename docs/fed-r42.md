# fed r42 — machines clipboard send/paste

Base `origin/main` 4f67de0 (r41 merge). Audit §10
(behaviors-left vs v1 6b5042c): full federation owed —
per-machine connections, merged threads/projects/tasks
lists, unified-accounts borrow opener, Machines pane
clipboard-auto. Verified at base: clipboard-auto landed
r41 (behavB); relay per-machine connections exist for
account/Pals/terminal legs; merged lists + borrow opener
still absent; explicit clipboard send/paste
(`clipboard.set`/`clipboard.get`, Paste from…) absent
everywhere. This lane ports that slice — the bounded
federation leg that rides the local daemon's relay, no
new connection model invented.

Record (v1 6b5042c `machines/clipboard.ts`,
`packages/koko-client/src/machineUtilities.ts` +
`types.ts`, `Composer.tsx` ComposerAdd):
- Send: read local clipboard; empty -> "Nothing to
  send"; over `MAX_CLIPBOARD_BYTES` (1 MiB, UTF-8) ->
  "The clipboard is too big to send … up to 1.0 MiB";
  else `clipboard.set {machine, text}` on the local
  daemon (it relays), notice `clipboardSentNotice`:
  "Sent clipboard to {name}" + bytes, or the buffer
  wording when `stored: "buffer"` (no desktop session,
  waits 10 minutes, Paste from there).
- Paste: `clipboard.get {machine}` -> `{text, source}`;
  empty -> "{name} has nothing to paste"; else insert
  at the composer selection, feedback "Pasted text".
- Targets (`sendTargets`): every other machine neither
  paused nor unpaired, offline kept ("Offline · sends
  when it returns"); sources (`clipboardSources`):
  online only (online/relaying/needs-update).
- Menu: composer + (`ComposerAdd`) sections "Send
  clipboard to…" / "Paste from…" under Add files,
  only when targets/sources exist.

Landed: `MachineAction::ClipboardSend/ClipboardPaste` +
`MachineOutcome::ClipboardSent/ClipboardText`
(machines_rpc, exact wire), target/source/cap/notice
helpers ported with v1 wording, `unpaired` members now
parse as Unpaired (were Online) so they never become
targets, rest fold (notices on the pill, paste text held
for main, refusals named, pane problem untouched),
composer + menu (Add files + both sections, live
machines only — seeded scenes keep the plain file
picker and snaps are unchanged), paste inserts at the
draft selection in poll. Single-flight machines guard
applies (busy press named, deviation from v1's
independent call); Add folder/stash/link menu rows keep
their existing strip surfaces, terminal Paste from…
still owed.

Tests: machines_rpc wire/parse/targets/cap/notice,
rest fold (sent/empty/refused), fake-daemon frames for
both methods with exact params, main selection-insert
+ live-gate.

Still owed (federation): per-machine connections for
merged threads/projects/tasks lists (+ machine_id /
checkout_machines fill, MachinesFooter, remote glyphs),
unified accounts/offers borrow opener UI, terminal
Paste from…, signed well-known proof on direct routes,
second-machine device verification (zero).
