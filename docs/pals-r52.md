# Pals chat-apps blur commit + remove-confirm expiry (r52 lane PALS)

Base: `origin/main` 30853b7. v1 judge: koko
`7d6028d` (re-verified latest main this lane,
v0.5.1 = pin/refs/bundled, no chase owed).
Recorded from v1 as text:
`apps/gpuix/src/pals/channels/ChatApps.tsx`,
`apps/gpuix/src/kit/NumberField.tsx`.

## Audit (what was actually left)

behaviors-r49 §2 Pals tail after r49–r51 (card
drag, delete AlertDialogs, memory search entries +
scope popover keys): create/settings model-picker
popover + multi-computer create target +
picked-image preview/drag-drop (big), chat-apps
"blur commit, remove-confirm 4s expiry, busy
spinner, refusal copy", group-detail keys,
desk/receipts keys. This lane takes the two
named chat-apps behaviors; both were real gaps
in `src/pals_settings.rs` (id boxes committed on
Enter only, `confirm_delete` armed forever).

## Landed

- Blur commit (v1 `IdField`/`NumberField`
  `onBlur={commit}` beside `onSubmit`):
  `channel_input` gains a `blur_commit` flag wired
  through Rune `on_focus_change`; owner/people/
  allowed-chats id boxes and the guest-reply limit
  commit on blur through the same `commit_ids` /
  `commit_limit` paths as Enter (queue only on a
  real move, busy-guarded by `channel_update`, so
  Enter-then-blur cannot double-send). Token boxes
  explicitly do not save on blur (v1 `TokenFields`
  has no blur save; Enter/button only, unchanged).
- Remove-confirm 4s expiry (v1 `confirmDelete`
  4000ms timer): `confirm_delete: bool` becomes
  `confirm_until: Option<f64>` armed at
  drawer-clock + 4.0 on first press; `Drawer::tick`
  (already polled while the drawer is open) lapses
  it at the deadline, so "Remove for good" falls
  back to "Remove" and the next press re-arms
  instead of deleting. Delete refusal still
  disarms at once. The `retry` synthetic tick
  (`f64::MAX/2`) neither moves the drawer clock
  nor lapses a confirm.
- Seeded paint unchanged (no confirm armed, no
  focus change in seeded scenes); no v1 ref frame
  for chat-apps exists in the parity set, so no
  parity % is claimed.

## Honest deltas / owed

- Busy spinner still dim stand-in; refusal copy
  still house shape, not v1 `problemSentence`
  (behaviors-r49 §2, unchanged).
- NumberField arrow-key step / Escape revert not
  ported (only its blur/Enter commit).
- Create/settings full model-picker popover,
  multi-computer create target, picked-image
  preview bytes + drag-drop still owed.
- Not release-ready: unsigned, no device test.

## Gates

Unit test: confirm armed at clock+4, alive at
+3.9, lapsed at +4.0, retry synthetic tick inert.
fmt/clippy/test results in lane report / CI.
