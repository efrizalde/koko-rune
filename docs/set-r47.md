# Settings r47: OMP profiles real (vs koko `7d6028d`)

Base `1b48e1e` (r46 merge), branch `feat/set-r47`.
Judge: koko `7d6028d`, read as text via `gh api`
(`settings/primary.tsx` `OmpProfiles`/`ProfileField`).

## Audit (owed list verified in code at `1b48e1e`)

- Shortcut recording: already real (`src/keybindings.rs`
  recorder + conflict + unassign + `koko.keybindings`
  device pref, root dispatch).
- Popover selects: still cycle-on-press repo-wide
  (`select()` in `src/settings.rs`); the menu seam needs
  trigger-anchored overlay positioning that escapes the
  section card clip — not one bounded slice, still owed.
- Window material: persisted/read real; OS translucency
  effect still owed (substrate).
- Icon set: cards paint, pick records only — v1 is six
  predownloaded artwork sets + downloadable packs
  (`icons/iconSets.ts`, `iconPacks.ts`); not one slice.
- Composer style: shape persists (`composer.shape`) and
  reads back; flat/legacy + translucent paint effect
  still owed.
- Queued tray: already deep (hold/resume, steer, edit
  in place with persisted ref, move up/down, paused
  rows); subagent/task/helper sections need daemon data
  the client does not hold yet.
- Quote persistence: already real (terminal citation
  chips ride `composer-quotes.json` with their draft).
- Declined variants: already deep (typed answer +
  attachments return, restore-pending notice, secret
  answers never return).
- Test notification: already real (`notify::post_test`,
  refused post named in the pane).
- Account rows: already real (default-for-provider,
  idle compaction, project checklist write the held
  document). **OMP rows were fake** — the select always
  painted "Use environment" and patched
  `omp_profile=default`, which `apply_patch_to_doc`
  drops: nothing persisted, no named profile, no
  project overrides, wrong description. This slice.

## Became real

- Models page OMP section is v1 `OmpProfiles` 1:1:
  "Default profile" / "New chats use this profile.
  Existing chats keep theirs." with the `ProfileField`
  source select — Use environment / OMP default /
  Named profile (house cycle-on-press like every
  select here; popover seam still owed repo-wide).
- Picking Named profile opens the name field (v1
  `setNaming`, no save yet); the field also paints
  while a name is stored. Enter saves, blur saves a
  changed name, blank never saves (v1 onSubmit/onBlur).
  Draft seeds from the stored value (v1 remount key).
- Persist real: default profile writes
  `providers.omp.env.OMP_PROFILE`, inherit deletes the
  key (never stores ""); siblings/unknown keys survive,
  whole-document `settings.update` queues via
  `edit_provider`. V1's spread materializing
  `project_profiles: {}` on every save is mirrored.
- Project overrides disclosure (v1
  `omp-project-overrides`, padding 18, chevron) when
  projects with paths exist: project select (cycle,
  remounts the field like v1's key) + `ProfileField`
  with inherit "Use default above", saving
  `providers.omp.project_profiles[path]`; inherit
  deletes only that path. Row copy verbatim ("Also
  applies to this project's worktrees.").
- Blank stored values read as inherit.

## Left

- Popover select menus repo-wide (this select cycles
  like the rest), icon-pack artwork/download, window
  material OS effect, composer flat/legacy +
  translucent paint, OMP image/audio support rows.
- No seeded scene paints the Models page, so parity
  snaps do not move; no Δ8 claim. Not release-ready:
  unsigned, no device test.
- Gate honesty: `cargo fmt --check` clean, ohmyrust
  audit `--changed` 0 errors (4 pre-existing warnings);
  targeted `cargo test omp_profiles` did not finish
  locally (12-lane contention on the shared target,
  killed after ~21min still compiling) — the test is
  in tree
  (`settings::tests::omp_profiles_save_default_and_project_like_v1`)
  and CI fmt/clippy/test must gate this slice.
