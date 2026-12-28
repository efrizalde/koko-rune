# Settings r55 — Projects select popovers

Lane `feat/settings-r55`, base `origin/main` `e59b61c`
(r54 merged, 96.4077/96.0904 vs `a29d4c6`). Judge:
koko `a29d4c6` (v0.5.2, re-verified latest main at
lane start), `settings/Projects.tsx` read as text.

## Audit (lane brief vs code at e59b61c)

Most of the brief was already real, re-verified:
shortcut recording/rebind registry (`keybindings.rs`),
notification rows + test notification, storage factory
reset + reclaim progress/poll (r46/r50), composer-style
preview cards + flat/legacy/translucent paint
(r49/r51), window-material opacity paint (r51),
General select popovers (r48/r52/r53), hardcoded reads
already honest-unknown live (`…`, never a claim;
integrations/skills/plugins real RPC reads still owed).
Biggest remaining named slice in scope: the Projects
pane's three selects still cycled on press — every
press silently rewrote the daemon `thread_cleanup`
field (or moved the project) with no menu and no way
to back out.

## v1 record (a29d4c6)

- `Projects.tsx`: Project (only when >1 project,
  options = projects, value = project id),
  Auto-settle inactive threads (only when
  `settings.older_after !== undefined`; options
  inherit "Use the general setting" + 
  `OLDER_AFTER_CHOICES`; inherit deletes
  `older_after`), Settle threads (`SETTLE_CHOICES`,
  absent reads `never`). All kit `Select`
  (settings surface, r48 record: item-aligned,
  open highlights selected, re-press closes,
  ↑/↓/Home/End clamp, Enter/Space pick,
  Escape/Tab close, change-only `onValueChange`).

## Ported

- Dynamic select seam on the r48 machine:
  `SelectMenu::{ProjectPick, ProjectOlderAfter,
  ProjectSettleAfter}` + `toggle_dynamic_select_menu`
  snapshots (value, label) options, selected index,
  cleanup target project id and the pane-computed
  trigger-centre anchor (row presence varies:
  project row, auto-settle row). Keyboard already
  generic in `rest::key`; tab switch already closes.
- Picks are change-only: project pick moves
  `cleanup_project` and drops the folders draft key;
  auto-settle pick merges into `thread_cleanup`
  (inherit = null patch = key deleted, siblings and
  unknown keys survive) and rides `settings.update`
  through the held document + outbox; settle pick
  patches `settle_after` the same way. Seeded scenes
  flip the mirror only, as before.
- Popover anchors frame-tested for all three
  triggers with/without the auto-settle row
  (selected option row over the 190 trigger, popup
  210 ending 1px right). Seeded scene
  `settings-projects-select` (auto-settle popover
  open) added to CI snaps; no v1 ref frame for the
  open state, no parity number claimed; closed-pane
  paint unchanged.

## Left (named, not hidden)

- Remaining cycle-on-press selects: Storage
  worktrees project filter (header accessory,
  variable-width trigger), OMP profile/project,
  max agents, compaction, schedules, pairing,
  quiet hours. Popover outside-press/type-ahead/
  fade/focus-return still owed (r48 tail).
- HelperHealthNotice, Source control, Preview
  folders; live provider options/marks; icon-set
  artwork (pick records only); integrations/skills/
  plugins real reads; OS translucency substrate;
  theme cross-fade/macOS poll; settings skeletons;
  account/recovery spoken results.
- Not release-ready: unsigned, no device test.

## Gate

- Tests: `projects_select_popovers_pick_and_patch`
  (open highlight, clamp, change-only, inherit
  deletes key + siblings survive in mirror and held
  doc, settle patch, re-press close, project pick
  drops folders key), frame
  `projects_select_popovers_align_over_triggers`.
- fmt/clippy/ohmyrust + CI in the lane report; CI is
  the full gate (fmt + clippy `-D warnings` + test +
  no-JS/Python + snaps).
