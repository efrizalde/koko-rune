# Settings r56 — OMP profile select popovers

Lane `feat/settings-r56`, base `origin/main` `bf2682a`
(r55 merged). Judge: koko `a29d4c6` (v0.5.2),
`settings/primary.tsx` (`ProfileField`, `OmpProfiles`)
and `settings/Compaction.tsx` read as text via gh api.

## Audit (lane brief vs code at bf2682a)

r55 landed the Projects select popovers; not redone.
Remaining cycle-on-press selects named there:
Storage worktrees project filter, OMP profile/project,
max agents, compaction, schedules, pairing, quiet
hours. Two audit corrections against v1 a29d4c6:
max agents is a v1 `NumberField` (min 1, max 16), not
a Select, so a popover there would be wrong; the
compaction selects (idle, per-agent threshold,
background start %) are kit Selects but the threshold
trigger is compact and centred in its 140 column, so
they need the dynamic seam widened with trigger
width/right-offset before they can land honestly.
Smallest complete slice that fits the r55 dynamic
seam as-is: the OMP pane's three selects, all 190
right-aligned triggers in one section. Every press
previously cycled the profile source (silently saving
`default`/deleting the key) or cycled the project,
with no menu and no way to back out.

## v1 record (a29d4c6)

- `ProfileField`: Select value inherit/default/named,
  options inherit label (`Use environment` default
  row, `Use default above` project row) / `OMP
  default` / `Named profile`. `onChange`:
  `setNaming(mode === 'named')`; non-named saves at
  once (`''` inherit deletes the key, `'default'`).
  Draft seeds from the stored value.
- `OmpProfiles`: Project Select options are projects
  (value path, label name); picking sets the project
  and remounts `ProfileField` (naming/draft reset).
  Save writes `providers.omp.env.OMP_PROFILE` /
  `providers.omp.project_profiles[path]`, siblings
  survive, whole-document `settings.update`.
- Kit Select surface as recorded r48/r55:
  item-aligned, open highlights selected, re-press
  closes, arrows clamp, Enter/Space pick,
  Escape/Tab close, change-only `onValueChange`.

## Ported

- `SelectMenu::{OmpProfile, OmpProject,
  OmpProjectProfile}` on the r55 dynamic seam:
  snapshot (value, label) options, selected index,
  project-path target for the project profile, and
  the pane-computed trigger-centre anchor
  (`omp_select_centers`: overrides closed/open, name
  fields shown/hidden). Keyboard already generic in
  `rest::key`; tab switch already closes; agent-page
  switch and the overrides disclosure now close it
  too.
- Picks are change-only: profile pick goes through
  `pick_omp_profile` (named opens the name field
  seeded from the stored value and saves nothing;
  inherit/default close it and save `''`/`default`
  through the held document + outbox, siblings
  survive); project pick moves `omp_project` and
  resets the naming draft. The old cycle survives
  only as a unit-path helper delegating to the same
  pick. Seeded scenes flip the mirror only, as
  before.
- Popover anchors frame-tested for all three
  triggers across overrides/named combinations
  (selected option row over the 190 trigger, popup
  210 ending 1px right). Seeded scene
  `settings-omp-select` (project-profile popover
  open) added to CI snaps; no v1 ref frame for the
  open state, no parity number claimed; closed-pane
  paint unchanged.

## Left (named, not hidden)

- Remaining cycle-on-press selects: Storage
  worktrees project filter (variable-width trigger),
  compaction idle/threshold/start (needs trigger
  width/right-offset in the dynamic seam), max
  agents (v1 NumberField, not a select), schedules,
  pairing, quiet hours. Popover outside-press/
  type-ahead/fade/focus-return still owed (r48 tail).
- HelperHealthNotice, Source control, Preview
  folders; live provider options/marks; icon-set
  artwork (pick records only); integrations/skills/
  plugins real reads; OS translucency substrate;
  theme cross-fade/macOS poll; settings skeletons;
  account/recovery spoken results.
- Not release-ready: unsigned, no device test.

## Gate

- Tests: `omp_select_popovers_pick_and_patch`
  (open highlight, re-press close, change-only,
  inherit->named direct jump saves nothing,
  named->default saves + siblings survive,
  project-profile target path, project pick draft
  reset), frame `omp_select_popovers_align_over_triggers`.
- fmt/clippy/ohmyrust + CI in the lane report; CI is
  the full gate (fmt + clippy `-D warnings` + test +
  no-JS/Python + snaps).
