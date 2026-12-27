# Report: r50 merged vs koko `7d6028d` — 2026-12-27

Koko main chased first and re-verified at merge
start and before push: still `7d6028d` (v0.5.1),
latest. Pin, refs and bundled kokod are all
`7d6028d` — no stale-pin label owed, no chase
scope this round.

All 9 settled r50 lanes merged into main off
`3e9c4c7` (origin/main re-checked, unmoved; every
lane head matched dispatch exactly): measure
`2c7025a`, find `4611d40`, dock `c54f3f2`,
transcript `0f10643`, onboard `bced2c6`, settings
`77ce041`, pals `d2ad4e6`, term `c239f8b`, tasks
`2ec8888`.

Plus sidebar, checked per dispatch: `feat/sidebar-r50`
`ccfced5` was pushed, worktree clean, complete
(thread/project context menus, pin, scoped new
chat + palette/menu fix), CI linux job success on
run 52085008328 — merged too, 10 lanes total.

Left unmerged, named: `feat/mach-r50` — no pushed
branch, no commits; worktree
`koko-rune-wt-mach-r50` holds only uncommitted
work (`src/machines_rpc.rs`, `src/settings.rs`
modified, `docs/mach-r50.md` untracked, off
`3e9c4c7`). No CI ever ran on it, completeness
unverified. Needs commit + push + linux green
before it can merge.

Merged head `0c26558`, pushed to main; this
report lands on top. Conflicts: `docs/port-map.md`
tail only, on dock/onboard/term/sidebar — unioned,
all Round50 rows kept, no markers, no duplicates.
Code auto-merged clean throughout (26 files,
+3522/−356 vs `3e9c4c7`).

Gate: local `cargo fmt --check` clean, ohmyrust
audit 0 errors. Local box starved, so clippy/test
gated in CI: run 52089295409 on merged head
`0c26558` (branch `merge/r50`): linux success
(fmt + clippy `-D warnings` + test + no-JS/TS/Python
gate + check-bundle + snaps). Windows job still
in progress at report.

## Parity

Exact figure is the measure lane's, vs
`7d6028d` refs at code head `f4c680e` (r49 merged),
independently reproduced there: **96.4069%
18-surface mean / 96.0898% per-image mean** —
3.5931 / 3.9102 behind, worst dock 95.1386,
best composer 98.0150, at the text-AA floor.
r50 lanes are behaviour work; no post-merge
re-measure claimed — merged snaps are captured
by CI 52089295409 for the next measure lane.

## Windows zips

Refreshed from `f4c680e` (r49 merged), on disk:
single `3dc19283` (60,544,752 B), installer
`06e9da11` (65,178,847 B), bundled kokod
`7d6028d`, unsigned (SmartScreen expected).
**Zip refresh owed from merged head `0c26558`**
(or this report head) once its windows job lands.

Not release-ready: unsigned, no device test.
