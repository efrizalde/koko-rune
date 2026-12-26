# Pals UI shell (r36 lane 3/12)

Base: v1 `6b5042c` (v0.5.0, Pals #1859/#248), still koko
main at lane start (checked 2026-12-26). Delta audit:
`docs/v1-6b5042c-delta.md` (unmerged
`docs/v1-6b5042c-delta` branch). Recorded from v1 source:
`apps/gpuix/src/pals/PalsSection.tsx`,
`GroupsSection.tsx`, `PalAvatar.tsx`, `marks.tsx`,
`pals.fixture.tsx`, `packages/koko-client/src/pals.ts`
(`palSections`, `palMark`, `palHue`, `PAL_MARK_LABEL`),
mount point in `apps/gpuix/src/Sidebar.tsx`.

## Landed (`src/pals_ui.rs`, disjoint module)

- Sidebar section between New chat / Resume and the
  Projects section label, v1 geometry: header 28
  (`Pals` muted 0.58, New Pal +, Pals options …), grid
  inset 10/10 gap 6, cards 68 tall radius 11, ringed
  28 avatar (pad 2, stroke 1 idle / 2 active, state
  colours from `palStateColor`) over 11px name
  (500, 600 + accent border when selected, hidden 0.55).
- Ordering `palSections`: pinned by creation, then last
  activity newest first, hidden by name behind options;
  8 cards before "Show N more" / "Show fewer".
- Empty state "No Pals yet"; Groups area under a
  non-empty list (header 24 + New group, rows 28 with
  up to 3 stacked 18px avatars at 0.62 step, talking
  dot, "Chat with several Pals at once" when empty).
- Options menu 200 wide: New Pal / Set up Pals… /
  Import Pal… / Show hidden Pals (N) with v1 disabled
  rule; show-hidden actually reveals hidden cards.
- Presses record `pals_ui::Intent` (open pal/group, new
  pal/group, set up, import) for the owning lanes and
  update selection locally; nothing is faked behind them.
- Paints nothing until `supported == Some(true)` (v1
  `supported !== true` renders null), so existing seeded
  scenes and older daemons keep the pre-Pals sidebar.
- Seeded scenes `pals`, `pals-dark`, `pals-empty` from
  v1's fixture (Riri/Scout/Rhea/Milo/Juno/Ivy + hidden
  Atlas, Release crew group talking, Riri selected;
  Milo error ring, Juno paused, Scout working).

## Owed (other lanes / follow-up)

- Daemon `pals.*` feed folding into `PalsUi` (supported,
  pals, groups, marks from thread state), Pal-owned
  thread filtering out of the ordinary chat list.
- Preset portrait assets (`assets/pals/*.jpg`,
  `riri.webp`) + uploaded avatar images; preset avatars
  currently paint v1's hue-initial fallback disc.
- Card context menu (right-click / Shift+F10 / hover
  overflow: open, move, pin/hide, duplicate, settings,
  transfer, delete), drag reorder, group row menu.
- Create/settings/detail/chat/group-chat/onboarding
  surfaces behind the recorded intents.
- Multi-computer filter + remote Pals list.
- Parity % vs 6b5042c refs: no Pals reference frame
  captured yet (pin lane refs pending); seeded snaps
  eye-checked only, no number claimed.
