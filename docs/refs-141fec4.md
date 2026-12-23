# v1 reference captures at `141fec4` (v0.4.2)

Pin chase `62b5248` ->
`141fec47af1b226aa64c808a1e138780c3ef9de5` (koko main
2026-12-23T16:52:16Z, merge PR #1670; still v0.4.2). Delta
audit `docs/v1-141fec4-delta.md`: 60 commits, 134 files,
zero `koko-protocol`/store/wire change, seed shapes
unchanged. Desktop chrome that may move seeded frames:
dock-changes path filter, sidebar split 5h/weekly usage
rings, queued Steer at rest, declined-question restore
notice. Same seeded scenes/profiles as the 62b5248
captures; scene/seed definitions stay in the
`docs/refs-*-b482d8f.md` set. Old `reference-62b5248/`
dirs stay until the new gate is accepted, then delete in
a separate commit. Every Δ8 number resets against the new
refs; judging bars re-derived by eye.

Fork-addon stamp guard (all five capture scripts): rebuild
unless `native/build/.refs-fork-commit` matches the
`native/FORK` commit in the v1 checkout. Vs 62b5248 the
FORK commit moves `40483e47` -> `a84c94ae`
(nested-columns-cache, vendored taffy), so the guard
itself forces a rebuild; cache key
`refs-addon-141fec4-v1` also forces a fresh addon build
regardless. Capture logs must show the addon built for,
or stamp-matched to, `a84c94ae` — anything else
invalidates the capture.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-141fec4` push (tools/refs/** +
xtask/** paths).

Note: koko main moved to `e64be9a` (PR #1648,
result-unknown tools, protocol snapshots change) minutes
after 141fec4. This capture is exactly vs 141fec4 and
labelled as such; e64be9a is the next chase
(`docs/v1-141fec4-delta.md` addendum).

## Capture + re-measure 2026-12-23

All five refs workflows success on `feat/refs-141fec4`
(sidebar 51387412868, r2 51387413460, dock 51387413184,
r4 51387412914, r5 51387412862). Every log: cache miss on
`refs-addon-141fec4-v1`, `building fork addon for FORK
commit a84c94ae…`, `v1 at 141fec47` — stamp guard proof,
no stale renderer. 48 PNGs + 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-141fec4/`,
all `v1_rev` = full 141fec4 sha, 1280×820. Eye-checked
samples (sidebar light, dock changes/history light):
seeded content, dock tooltip artifact as before, no
WhatsNew/update dialog, no error toast; dock changes and
history both show the new `Filter files` row (f6b138f)
that koko-rune does not paint yet. 42/48 frames
byte-identical to `reference-62b5248/`; differing:
dock changes light/dark (old-vs-new Δ8 99.15/98.10),
dock history light/dark (96.90/96.06) — the filter row —
plus schedules-light + tasks-light at Δ8 100.00
(clock-text only, as before). Split usage rings, Steer
at rest, and question-restore copy do not appear in the
seeded frames (sidebar/transcript/composer/requests
byte-identical), so those owed items stay unmeasured.

Re-measure vs CI 51387413315 snaps (branch head 41e5121,
main 0d66f2d + pin bump), Δ8, 48 frames, **vs 141fec4**:
**18-surface mean 94.65** (94.6484 unrounded, dock tabs
one surface, 5.35 behind), per-image 93.95 (93.9525,
6.05 behind). Sidebar 96.81, composer 96.77, onboarding
96.46, tasks 96.37, schedules 95.84, settings-agents
95.32, settings-accounts 94.95, settings-appearance
94.74, picker 94.50, machines 94.41, requests 94.40,
palette 94.13, transcript 94.06, settings-general 93.66,
terminal 93.23, find 93.23, projects 92.91, dock 91.86
(files 93.47, previews 92.86, notes 92.51, pulls 92.01,
changes 91.59, editor 90.74, history 89.88 worst tab;
history-dark 89.33 worst frame). The dock filter row is
the visible regression vs the 62b5248 gate: changes and
history carry a v1 row koko-rune lacks — porting it is
the first parity slice this pin creates. Bundled kokod
pin 141fec4, unsigned, no device test. Numbers are exact
vs 141fec4 only; koko main e64be9a (result-unknown,
protocol change) is already past this pin and is the
next chase — do not present 94.65 as vs latest main.
