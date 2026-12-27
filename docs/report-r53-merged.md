# Report: r53 merged vs koko `7d6028d` — stale vs `a29d4c6`

Koko main moved during the round to `a29d4c6`
(v0.5.2, 360 commits ahead of `7d6028d`), re-verified
at merge time: still `a29d4c6`. Pin, refs and bundled
kokod remain `7d6028d` — no fake pin bump in this
merge. Every number and zip below is measured/built
against `7d6028d` and is **stale vs latest
`a29d4c6`**; the chase (pin + bundled kokod bump,
refs recapture, delta features — repo clone, Storage
worktrees, sidebar worktree groups, skill
insert-as-text, a11y speech bulk, perf; full list in
`docs/report-r53-measure.md`) is owed next round.

All 12 r53 lanes merged off origin/main `4ac3d56`
(re-checked, unmoved; every lane head matched its
origin branch and dispatch exactly): measure
`2a82a97`, dock `dc60d6e`, findproj `764bf61`, tt
`5397331`, pals `947547e`, set `fed3ce4`, comp
`ea5dce3`, dockbeh `b9c4d62`, mach `91ce070`, tss
`af70016`, dlg `eda3e3c`, usage `78cb835`. Nothing
left unmerged; all 12 verified ancestors of the
merged head.

Merged code head `2b0d2b8`, pushed to main; this
report lands on top. Conflicts: `docs/port-map.md`
tail on findproj/tt/pals/set/comp/dockbeh/tss/dlg/
usage — unioned, all Round53 rows kept, no markers.
One code conflict, both intents kept:

- `src/main.rs` overlay stack (comp × dlg): comp's
  `image_viewer::overlay` and dlg's
  `network_intro::overlay` both added at the same
  slot after `whats_new`; both now paint, image
  viewer first, network intro above it.

Lane CI at lane heads: all 12 completed success
(measure `52163749451`, dock `52166632129` — code
`409245e` linux+windows green in `52165554300`,
findproj `52163525820`, tt `52165527029`, pals
`52116979637`, set `52165211024`, comp
`52166259556`, dockbeh `52115770531`, mach
`52165637172`, tss `52163974932`, dlg `52163612946`,
usage `52165455622`). No lane dropped, none red.

One merge-only fix on the merge branch (`2b0d2b8`):
tss's space-prefs roundtrip test failed in a bare
package build — `space-views` keys came back sorted,
because only xtask's `serde_json` enabled
`preserve_order` and workspace feature unification
hid it in CI. The app dependency now enables
`preserve_order` itself, so first-remembered key
order (v1 JS object order) holds in the shipped
binary too; the roundtrip passes bare and workspace.

Gate: local `cargo fmt --check` clean, clippy
`--workspace --all-targets -D warnings` clean,
`cargo test --workspace` 746 + 12 passed, ohmyrust
audit 0 errors (107 warnings). CI run `52175239553`
on merged head `2b0d2b8` (branch `merge/r53`):
linux success (fmt + clippy `-D warnings` + test +
no-JS/TS/Python gate + check-bundle + snaps);
windows still in progress at report.

## Parity

Exact figure is the measure lane's, vs `7d6028d`
refs at `30fb2c9` (`docs/report-r53-measure.md`):
**96.4069% 18-surface mean / 96.0898% per-image
mean** — 3.5931 / 3.9102 behind, worst dock
95.1386, best composer 98.0150, at the text-AA
floor, **stale vs `a29d4c6`**. Lane-measured
findproj delta vs the same `7d6028d` refs (CI
`52116402462` snaps): find surface 95.5400 →
95.5541 (+0.0141 surface; light/dark +0.0128 /
+0.0098), projects unchanged. No post-merge
re-measure claimed — merged snaps are captured by
CI `52175239553` for the next measure lane, which
owes the `a29d4c6` chase first.

## Windows zips

On disk, refreshed by the measure lane from
`30fb2c9` (r52 merged code), **stale-pin vs
`a29d4c6`**:

- `~/workspace/koko-rune-windows-single.zip`
  sha256 `b361e398c9e74b760bb3238a277c6c3860eca
  0c527b9d9fb3d1b44ae34a5aa06`, 60,870,270 B,
  single entry `koko-rune.exe`.
- `~/workspace/koko-rune-windows-installer.zip`
  sha256 `3cf1039dd8a23c2a88ce01c2cc886e2b46442
  62f8c8ebf9fdf6525b4436a2e77`, 65,382,808 B,
  single entry `koko-rune-setup.exe`.

Bundled kokod `7d6028d` (stale vs `a29d4c6`),
unsigned (SmartScreen expected). Refresh from the
merged head `2b0d2b8` is **owed**: its windows CI
job was still in progress at report, so no green
merged windows artifact existed to install within
bound. Not release-ready: unsigned, no device test.
