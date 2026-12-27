# Round 54 dock/editor: a29d4c6 spoken delta (notes + fix popover)

Lane `feat/dock-r54`, base origin/main `ed716f2`.
Judge: v1 `7d6028d` -> `a29d4c6` (360 commits), dock /
editor / diff / files / pulls delta audited whole from a
local shallow fetch (compare API file list caps at 300):
12 files, +476/-27, all under `dock/` + `pulls/`. No
editor, diff, explorer, or files change in the delta.
The delta is spoken accessibility plus three small
behavior fixes:

- `dock/notesPaneSpoken.ts` (+test, Notes.tsx wiring)
- `pulls/actions/fixPopoverSpoken.ts` (+test, FixPopover
  + JobLog busy wiring)
- `dock/Agents.tsx` + `workflowView.tsx`: stop sends
  `seen_through: thread.last_seq`
- `pulls/detail/model.ts`: rename title limit 255 for
  Bitbucket Cloud too (was GitLab only)
- `pulls/ghSetup.ts`: sheet identity by object, not title

## Landed (biggest contained slice: both spoken units)

- Notes pane spoken 1:1 in `src/spoken.rs`
  (`notes_pane_spoken`, `notes_pane_spoken_sections`,
  `notes_pane_spoken_key`): loading / failed-empty stay
  silent, settled counts by section, capped rows name
  showing-of-total, a category entirely past the cap
  still counts, uncategorized alone reads Recent.
  Wired in `dock.rs` notes pane: zero-size polite status
  announcer (palette/settings seam), sections computed
  from the same pinned/group counts the pane paints
  (empty categories omitted, v1 `groupNotes`), scope =
  project name / `this project` / `Global`, keyed by
  thread + line so a thread switch remounts it. Seeded
  scene paint unchanged by construction (zero-size);
  no Δ8 movement claimed, dock 95.1386 / editor-dark
  94.28 vs 7d6028d stands, refs still 7d6028d.
- Fix popover spoken + send store 1:1 in `src/spoken.rs`
  (`fix_popover_spoken`, `fix_popover_send_identity`,
  `FixPopoverSends`): failure > sending > blocked >
  silence; send outlives unmount, duplicate begin
  refused, success settling while away claims no
  navigation, failure settling while away is kept and
  spoken on return, speaker/claim transfer to a
  remaining popover, member-repo identities independent.
  Tested, unwired: rune has no PR-detail / JobLog /
  FixPopover surface yet (same pattern as the other
  spoken lines), so the store is held by the future
  popover, not a global.
- Tests mirror both v1 test files case for case
  (expected strings verbatim).

## Owed from this delta (no substrate in rune yet)

- FixPopover/JobLog UI wiring: busy disables the
  "Fix with agent" button while a send is in flight.
- Agents/workflow stop `seen_through`: no Agents pane
  in the rune dock; composer `threads.interrupt` also
  lacks `seen_through` (pre-delta gap, composer lane).
- PR rename title limit (Bitbucket 255): no PR-detail
  rename surface.
- ghSetup sheet identity: no gh setup sheet.
- Notes announcer exact refill: v1 clears then fills
  after 50ms keyed by machine+thread; rune remounts by
  thread+line key (dock has no machine id, render has
  no fill timer). Full-editor swap also drops the
  announcer (v1 pane has no such swap).
- Prior owed unchanged (behaviors-r49 §5): PR detail,
  Notes page, artifact webview, dock resize, tab drag /
  menu / persistence, rich-markdown/binary diff
  previews, commit-history picker.

Not release-ready: unsigned, no device test.
