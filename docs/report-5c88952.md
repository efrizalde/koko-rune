# Report: koko-rune pin chase to `5c88952` (v0.4.4) — lane A

Lane A pin finish, 2026-12-24. Koko latest main
re-verified at lane start and during the lane:
`5c889523ed4f3dfa008d4b44fd1492c7cb88a2c1`
(0.4.4, merge PR #1712) — not moved past 5c88952.
Base `origin/main` `0238e8f` (mean 95.9803 vs
4f45f35 refs); unmerged `feat/refs-5c88952`
(`558cfa0`) merged/finished on
`feat/pin-5c88952-finish`.

Pin moved together, one lane: refs re-captured in
CI at 5c88952 (all five refs workflows success at
`083e802`: sidebar 51532099374, r2 51532099527,
dock 51532099482, r4 51532099368, r5 51532099486;
48 PNGs + 6 manifests under
`parity/*/reference-5c88952/`, `v1_rev` = full
5c88952 sha), bundled kokod pin
(`src/bundle.rs` `KOKOD_PIN`, ci.yml checkout ref,
docs/bundled-kokod.md), and the capture harness
(`tools/refs/`, refs workflows, cache keys,
xtask parity/seed) all at 5c88952. Detail:
`docs/refs-5c88952.md`, delta audit
`docs/v1-5c88952-delta.md` (8 commits, 10 files:
mobile find sent-message jump list, mobile-only,
not ported; 0.4.4 version/release-history bump).

0.4.4 desktop strings: no hard-coded app-version
or release-history/whats-new surface exists in
`src/` (version shown live comes from the daemon;
grep verified — the only changelog hit is seeded
fixture text), so there is no desktop string to
port without building a new surface; the
release-history surface itself stays a
pre-existing unported gap, not new in this delta.
Seed/fakedaemon version strings moved
0.4.3 -> 0.4.4 (`xtask/src/seed.rs`), and the
bundled kokod at 5c88952 reports 0.4.4. No
desktop seeded-surface, wire, or seed-shape
change in the delta.

Re-measured independently in this lane (tracked
`parity/*.png` snaps vs `reference-5c88952/`,
Δ8 whole-frame 1280x820, 48 frames, per-frame
2dp): **18-surface mean 95.9803% (4.0197
behind), per-image 95.5127% (4.4873 behind)** —
identical per frame to the 4f45f35 measurement,
as the mobile+version-only delta predicts
(35/48 new refs byte-identical to predecessors,
13 differing at Δ8 100.00 vs predecessors).
Composer 97.45, sidebar 97.445, settings-agents
96.995, tasks 96.955, settings-accounts 96.86,
schedules 96.755, onboarding 96.535, machines
96.42, requests 96.20, settings-appearance
96.015, palette 95.68, settings-general 95.46,
picker 95.345, transcript 95.145, projects
94.835, find 94.75, terminal 94.69, dock 94.11
worst surface (files 94.945, notes 94.70,
previews 94.285, pulls 94.15, changes 94.025,
history 93.64, editor 93.025 worst tab;
editor-dark 92.85 worst frame). Eye-checked
dock-editor dark snap vs the 5c88952 ref:
v1-like, same layout/content, text AA the tell,
no clipping/breakage. These numbers are exact
vs latest koko main 5c88952.

Gate in this lane: `cargo fmt --check` clean,
`cargo clippy --workspace --all-targets
--all-features -- -D warnings` clean, ohmyrust
audit 0 errors. CI + windows zip refresh:
recorded below once green.

## CI + windows deliver (2026-12-24)

CI run 51536045770 at `558cfa0` (this lane's
parent; docs-only diff to `c27c925`) completed
success, linux + windows both green. Windows
zips refreshed from its `koko-windows` artifact,
byte-identical, single-entry, `unzip -t` clean:

- `~/workspace/koko-rune-windows-single.zip`
  53,925,153 B, sha256
  `be57b5807fc1081697edfe18cecd7125d987cfd5724831b13cd77164144bd5f4`
  — exactly `koko-rune.exe` (136,839,680 B),
  double-click, bundled kokod 5c88952 (0.4.4)
  embedded, own KokoRune data/port/token, v1
  `~/.koko` never read.
- `~/workspace/koko-rune-windows-installer.zip`
  58,577,837 B, sha256
  `3e57b8906851d48d2a3447d7c98ae8832f960f2b9e79fbec09d435b482b35253`
  — exactly `koko-rune-setup.exe`
  (59,112,399 B), per-user, no admin.

These supersede the round-15 `0238e8f` zips
(bundled kokod 4f45f35). No JS/TS/Python in
either zip. Koko main re-verified still
`5c889523ed4f3dfa008d4b44fd1492c7cb88a2c1` at
deliver time. Unsigned (SmartScreen may warn),
Grope's Windows device test still zero — not
release-ready.
