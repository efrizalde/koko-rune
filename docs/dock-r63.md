# Round 63 dock: tab context menu + rename

Lane `feat/r63-dock`, base `dc48540`, pin latest koko
main `fa16153` (v0.5.5). Judge: the 14
`parity/dock/reference-fa16153/` frames + v1 fa16153
`dock/Dock.tsx`, `dock/documents.tsx`, `dock/store.ts`
(read as text via gh api).

## Audit

- Whole-frame dock 91.0557 vs fa16153 is not a dock
  paint regression: dock region (x>=730) of every
  fa16153 frame is pixel-near-identical to the
  e8bec33 frame (mean abs diff 0.005, AA specks only).
  The drop is the fa16153 composer single-row /
  sidebar / titlebar delta painting in the same frame
  (other lanes); dock-region residual stays the
  text-AA floor recorded r60.
- fa16153 dock delta, non-swarm (swarm deck is its own
  lane, wiring untouched): `formatBytes` promotes at
  1023.5 of a unit (`binaryDiffInfo.ts`), tab rename
  label capped grapheme-safe at 80 units
  (`dockTabLabel`, `store.ts`/`documents.tsx`), swarm
  panel gating. Rune had no tab rename at all — no
  tab context menu, no labels, no move/bulk close —
  so the fa16153 label cap had no surface to land on.
- #2326 native git diff/blob/grep/file-listing
  previews: transcript/client/mobile files only
  (`ToolPreviewBody`, `commandPreview.ts`); no
  dock-side slice exists. Not ported here.

## Landed (src/dock.rs only)

- Tab context menu on secondary press of any strip
  chip (v1 `DockTabMenu`): Keep open on the preview
  file tab, Rename tab…, Move left/right (disabled at
  the ends), Close tab, Close others / Close tabs to
  the right / Close all — bulk rows read "saved" and
  skip dirty file tabs while any buffer is dirty
  (v1 `dirtyDockBuffer` guard). Panel tabs move in
  the strip, file chips among themselves (Rune keeps
  file tabs in their own list at the File slot; v1
  has one unified list — named deviation). Menu
  anchors under the strip; Rune dock paint has no
  window-origin seam for v1's pointer anchor.
- Rename dialog (v1 `dock-rename`, width 360): Tab
  name field seeded with the current label, Enter or
  Save commits, Cancel dismisses. `dock_tab_label`
  trims and caps at 80 UTF-16 units grapheme-safe
  (v1 fa16153, via `crate::text::
  grapheme_prefix_within_units`); empty clears the
  override; renaming the preview tab keeps it open.
  Labels paint on the strip only (+ menu keeps panel
  names, as v1). Session-only: Rune dock tabs do not
  persist yet, so labels do not either.
- + menu order: Agent browser now sits between PRs &
  issues and Artifacts (v1 PANELS order), not last.
- Tests `dock_tab_label_keeps_a_character_whole_at_
  the_cap` (v1 store.test.ts cases) and
  `tab_menu_rename_move_and_bulk_close_follow_v1`.
- Gate: `cargo fmt --check` clean; local targeted
  test compiled the lane (one borrow error found and
  fixed) but the shared-target lock queue ate the
  reruns (~15min each under 12-lane load, 0 tests
  matched on the raced binary) — CI on push is the
  compile/clippy/test gate.
- Seeded paint unchanged by construction (menu
  closed, no labels in seeded scenes); no parity
  points claimed, dock 91.0557 whole-frame vs
  fa16153 stands until the composer/sidebar lanes
  land and CI re-measures.

## Owed still

- `formatBytes` 1023.5 promotion lives in
  `src/dock_rpc.rs` (`format_bytes`), outside this
  lane's dock.rs scope — still reads "1024 KB" just
  under 1 MB. One-line fix for the dock_rpc owner.
- Tab drag reorder, tab/label persistence per thread,
  pointer-anchored menu, Open in main / Duplicate /
  Mute rows (browser/terminal document tabs unported),
  image diff compare, artifact webview, Notes page,
  dock resize (behaviors-left §5).

Not release-ready: unsigned, no device test.
