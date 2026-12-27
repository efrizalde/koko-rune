# Pals delete confirms (r50 lane PALS basics)

Base: `origin/main` 3e9c4c7. v1 judge: koko
`7d6028d`. Recorded from v1 as text:
`apps/gpuix/src/pals/DeletePal.tsx`,
`PalSettings.tsx` Lifecycle, `SavedMemories.tsx`,
`kit/AlertDialog.tsx`, `store.ts` `askDeletePal` /
`deletePal`.

## Audit (basics: list/open/chat/create/settings)

List/open/chat/create/onboarding/drag all landed
(r36–r49); the owed basic in settings was the
delete-confirm AlertDialog shape (behaviors-r49
§2, pals-r49 owed tail). Two entry points faked
it inline: settings Lifecycle "Delete…" opened
an inline card inside the drawer (switch instead
of v1's checkbox, no busy guard, duplicate
`delete-pal-*` keys, refusal toasted twice —
dialog line + drawer notice), and the memory
editor's delete confirm was an inline card under
the fields. v1 routes every Pal delete through
one `askDeletePal` AlertDialog (448) and memory
delete through a 420 AlertDialog.

## Landed

- `PalsUi::ask_delete` is the one ask path: card
  menu / title actions (Intent) and settings
  Lifecycle "Delete…" all open the same 448
  dialog (keep-conversations checkbox default on,
  built-in copy, busy guard, refusal line stays
  on the dialog). Drawer `confirm_delete` /
  `keep_threads` state and the inline card are
  deleted; a delete refusal no longer also
  toasts from the drawer. Success still closes
  the drawer (existing settle).
- Overlay order: `pals_ui::overlay` now mounts
  after `pals_settings::overlay`, so the dialog
  asks over the drawer (before, it would have
  painted underneath it).
- Memory delete: `pals_memory::delete_overlay`
  paints the v1 420 AlertDialog (scrim, title,
  scope note, Cancel / Delete memory) over
  whichever surface mounted the editor (Settings
  Memory, Pal drawer, receipt sheet); confirming
  closes the dialog at once and queues
  `memory.delete` (v1 `AlertDialogClose`);
  Escape closes only the confirm, editor stays
  (`close_delete_confirm`, innermost-first in
  main's Escape chain). Inline card deleted.
- Seeded `pals-delete{,-dark}` (Lifecycle drawer
  + dialog over it) and
  `pals-memory-delete{,-dark}` scenes + CI snaps.
  No v1 ref frame for either dialog exists in
  the parity set, so no parity % is claimed.

## Honest deltas / owed

- Dialog paint is the local popover token, not
  v1's glass AlertDialog card; no enter/exit
  tween, no focus return / Cancel autofocus
  (no focus model for dialog buttons yet —
  same delta as the existing delete dialog).
- Refusal copy is the daemon's line on the
  dialog, not v1's `problemSentence` toast.
- Memory feed/popover, settings-search memory
  entries, scope select popover still owed.
- Not release-ready: unsigned, no device test.

## Gates

fmt clean local. Local test memory-starved under
the swarm (timed out compiling), CI is the gate
stated plainly: linux success at `dff3477` (run
52081842907, fmt/clippy `-D warnings`/test/snaps)
after two recorded fix rounds (memory-delete
borrow; clippy let-and-return + bool param).
Seeded delete snaps eye-checked: dialog over the
Lifecycle drawer light, memory dialog dark, both
clean. New unit test: memory delete confirm
Escape keeps the editor; settings delete-refusal
settle updated to dialog-owned. Windows job in
progress at report.
