# Round55 seeded new surfaces + requests/projects

Lane `feat/seeded-r55` off origin/main `e59b61c`
(r54 merged, 96.4077/96.0904 vs koko `a29d4c6`).

## Audit

The 48 seeded ref frames do not cover the a29d4c6
surfaces (docs/report-r54.md denominator caveat).
Of those, three exist in rune but had no seeded
scene, so CI never painted them:

- sidebar worktree groups (#267, r54 side lane) —
  grouping defaults off and seed rows carry no
  worktree, so no frame ever showed a cluster row.
- Settings > Storage worktrees (r54 set lane) —
  section paints only with `storage.worktrees.v1`
  and rows; no scene seeded either.
- Usage Profile (r54 term lane) — tiles/calendar
  need profile rows; no usage scene existed at all.

Still unseeded because unimplemented (other lanes,
not seeded here): CloneProject dialog +
`projects.clone` wiring, startup recovery screen,
update-surface host. Seeding those before they exist
would paint nothing.

## Landed

Six scenes (light/dark), all in the CI snap capture
(127 -> 133 snaps):

- `projects-worktrees{,-dark}`: grouping on, Alpha
  `koko/retry-backoff` cluster open (holds the
  selected row), Beta `koko/offline-queue` folded
  so the count paints, empty Pals section seeded
  like the other sidebar scenes.
- `settings-storage{,-dark}`: Storage tab with
  stats + worktrees supported, four measured rows
  across two projects (in-use / safe / dirty /
  safe), so filters, group headers, free-up button
  and health labels all paint, no "Measuring…".
- `usage-profile{,-dark}`: Usage page, provider
  rows + profile project/model rows + 182 day rows;
  `usage_now` pinned to 2026-12-28 12:00 UTC so the
  26-week calendar frame is deterministic.

Test `seeded_new_surfaces_paint` asserts each scene
paints its surface keys (cluster rows, free-up +
show filter, profile + calendar + pinned day).

These are capture targets: no v1 ref exists for
them yet, so no Δ8 is claimed for the new frames.
Next refs round should capture the same three
surfaces in v1 and add them to the denominator
explicitly, not silently.

## Requests/projects worst-frame audit

Measured from merged-main CI `52189975954` snaps vs
`reference-a29d4c6`, `xtask compare` Δ8 whole-frame
+ regions, eye-checked dark frames side by side:

- projects 95.84 / projects-dark 95.50 (worst of
  the pair); sidebar region 93.69/92.89, main
  96.52/96.33.
- requests 96.72 / requests-dark 96.46; sidebar
  93.74/93.09, main 97.66/97.52.

Layout/content identical by eye in both; the
sidebar region is the drag in every sidebar-bearing
frame and the residual is the text-AA floor
(docs/text-aa.md), not a structural defect in
requests/projects paint. No paint change made on a
guess; seeded frames unchanged by this lane, so
96.4077/96.0904 vs a29d4c6 stands.

Eye-checking the new dark frames found a real bug
the unseeded surface hid: the Usage page titlebar
painted "Tasks" (the rail-page crumb fell through
to a Tasks literal). Fixed to "Usage"; the seeded
scene also seeds the daily-cost timeline so the
chart paints instead of an empty axis.

## Gate

CI `52201714698` linux success on `f4fa3aa`
(fmt/clippy/test/no-JS/check-bundle/snaps, 133
snaps); projects/requests snaps byte-identical to
merged-main `52189975954`. Local build OOM-killed
under the 12-worker round, CI is the gate of
record. Not release-ready: unsigned, no device
test.
