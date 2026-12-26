# Pals card menu (r39 lane PALS CARD MENU)

Base: `origin/main` aa1a9a0. v1 judge: koko `6b5042c`
v0.5.0. Sources read at 6b5042c:
`apps/gpuix/src/pals/PalsSection.tsx` (`useRowMenu`,
`PalCard`, `PalMenu`/`PalMenuItems`), `palOrder.ts`,
`DeletePal.tsx`, `store.ts`
(`setPalFlags`/`duplicatePal`/`deletePal`),
`transfer/ComputerPals.tsx` (`PalTransferItems`),
`transfer/TransferDialogs.tsx` (export dialog),
`transfer/logic.ts` (`gapSummary`), `nav/overlay.tsx`
(`ContextMenu`/`MenuItem` metrics).

## Audit (before)

- Secondary-press a card opened settings directly
  (r38 stand-in); no menu, no corner overflow, no
  Shift+F10, no pin/hide/duplicate/export/delete
  entry from the card, no local card order.
- Title-bar actions Delete settled as a named
  refusal ("Deleting a Pal isn't in this build yet").
- Section options lacked v1's Hidden list with
  per-Pal Show.

## Ported (`src/pals_ui.rs` + main scenes/Escape)

- Same menu from right-click (at the pointer),
  Shift+F10 / Menu key on the focused card (below
  the card), and the quiet corner overflow
  (18px, top-right 3, shown on hover/focus/menu
  open, v1 paint). Cards are focusable; Enter/Space
  opens. Panel 200 wide, v1 item order/metrics
  (26 rows, 16px icons): Open, Move up, Move down,
  Pin/Unpin, Hide/Show, Duplicate (never built-in),
  Settings, Export…, separator, Delete… (red).
  Outside press (scrim) or Escape closes; arrows
  move the active row (disabled rows skipped,
  wraps), Enter picks.
- Move up/down: v1 `palOrder.ts` — saved order
  overlays the default sections (`orderPals`),
  stepping clamps at the ends (rows disable there),
  offscreen saved ids stay as a tail, persisted to
  `pals-order.json` (`{order:[ids]}`, tmp+rename)
  in the KokoRune app root. Loaded on first live
  connect; seeded scenes never read/write it.
  Drag reorder remains its own owed lane.
- Pin/Hide queue `pals.set_flags` (answer folds via
  the existing settle; offline settles named).
  Duplicate queues `pals.duplicate`, puts the copy,
  toasts "Made {name}". Open/Settings ride the
  existing intent paths.
- Delete… (card menu and title-bar actions) asks
  v1 `DeletePalDialog` (448): built-in vs plain
  copy, "Keep conversations as chats" on by
  default, Cancel/Delete Pal; busy-guarded
  `pals.delete {confirm, keep_threads}`, refusal
  keeps the dialog with the daemon's line, success
  drops the Pal, closes, toasts "Deleted {name}".
  The settings drawer's inline confirm is unchanged
  and still settles through the drawer.
- Export… asks v1 `ExportPalDialog` (480): memory /
  about-you choices off by default, v1 copy.
  Reconciled at r39 merge with the transfer lane:
  one export dialog — card-menu Export opens the
  transfer dialog (`ask_export`), Save file queues
  `pals.packages.export`, the answer waits for the
  native save panel in poll; dismissing it keeps
  the dialog (v1), refusal/write failure keeps it
  with the reason, success toasts
  "Exported {name}" plus the v1 left-out line.
- Section options: v1 Hidden separator + label +
  per-Pal row with Show detail (`pals.set_flags`
  hidden=false).
- Seeded scenes `pals-card-menu{,-dark}`,
  `pal-delete`, `pal-export-dark` (+ CI snaps;
  `pal-export` is the transfer lane's light scene).

## Still owed (exact)

- Move to computer… (v1 shows it only networked +
  non-built-in): needs machine member/feature facts
  and the move dialog — multi-computer lane, with
  the computer filter / remote Pals list / import
  inspect-install. The menu paints no dead row.
- Drag reorder (order file + step already here);
  group row menu + group settings/delete.
- Menu exit motion / icon micro-motion (v1 overlay
  tween); preset portraits in cards (unchanged).
- Parity % vs 6b5042c refs: no Pals reference frame
  captured yet; seeded scenes eye-checked only, no
  number claimed. Not release-ready: unsigned, no
  device test.

## Gate

fmt + clippy `--all-targets -D warnings` + unit
tests (menu items/pick queues/duplicate settle,
move step + order overlay + file round-trip,
delete ask/confirm/refusal/success, export
refusal/write/left-out line). `CARGO_BUILD_JOBS=2`.
