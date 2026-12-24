# Deliver r23: windows zips refreshed — 2026-12-24

Latest efrizalde/koko main re-verified `04b022b` (v0.4.5)
at lane start and end; pin/refs/bundled kokod unchanged.
Bundled kokod is built in CI from koko
`04b022b1c907021d032c49e50e300ce0875c1948`
(.github/workflows/ci.yml).

Windows zips refreshed from the newest green main CI
within the lane bound: run 51619023571 on `a817d5a`
(completed success, linux + windows; windows finished
2026-12-24T16:59Z). `a817d5a` is docs-only on top of
`df14b40` (merge onboarding-r21), so the shipped code
includes the onboarding-r21 paint fix the previous
`14d1753` zips lacked. Run 51625155168 on `2f2330e`
(docs/report-r22 + parity onboarding PNGs only over
`a817d5a`) was still in progress at lane end; no code
delta owed from it.

- `~/workspace/koko-rune-windows-single.zip`
  54,218,617 B, sha256
  `bccf63dc46b0cd7fab67ae3473d2be7b18424a6239e172e22131e3cc72b69238`
  — exactly `koko-rune.exe` (137,800,704 B), double-click,
  bundled kokod auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  58,744,004 B, sha256
  `4480f964bc9009afd40d3c2442f01ea5a5589a7a0c0c43f79d65cd17f9d13515`
  — exactly `koko-rune-setup.exe` (59,278,968 B),
  per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single PE (`MZ`) payload each.
Supersedes the `14d1753` zips (single `a027c1a3…`,
installer `d9b35361…`).

Unsigned (SmartScreen may warn), Grope's Windows device
test still zero — not release-ready.
