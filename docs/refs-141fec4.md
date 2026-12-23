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

## Capture + re-measure

Pending first push.
