# Deliver r49 vs koko `7d6028d` — 2026-12-27

Latest efrizalde/koko main re-verified at lane
start and end:
`7d6028db3a54f758dffb2b936c56197fc121367b`
(v0.5.1), unchanged. Pin/refs/bundled kokod all
`7d6028d`; no chase owed, nothing stale-pin.

## Windows zips refreshed

First green windows CI at/after the r48 merged
head: run 52067998968 on
`9e0bc2ed08ccdfabe8f8ba13f1ae190533eb0d39`
(linux success 06:19:31–06:23:31Z, windows
success 06:19:27–07:08:45Z). `53e4a79` on top
is the docs-only r48 report commit; its run
52069287880 windows job was still in progress
when `9e0bc2e` went green, so the zips are
`9e0bc2e` builds — named as such, not `53e4a79`.
Artifact `koko-windows` copied byte-identical
(sha256 matched before/after copy) to:

- `~/workspace/koko-rune-windows-single.zip`
  60,506,438 B, sha256
  `fa1df0ea321e5ce4fa1b1391cc6fa227d4207baa312110e609046c24a240f983`
  — exactly `koko-rune.exe` (154,447,360 B),
  double-click, bundled kokod auto-started, own
  KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  65,155,415 B, sha256
  `5e6d426a63609c47a72afe3d13b803b9670b3c5c75e4579b995593ad7cc6c302`
  — exactly `koko-rune-setup.exe` (65,688,774 B),
  per-user Inno Setup, no admin.

Bundled kokod built in CI from pin
`7d6028db3a54f758dffb2b936c56197fc121367b`
(.github/workflows/ci.yml `ref:` line verified
at `53e4a79`/`9e0bc2e`); windows job smoke
(embedded-kokod extraction under own bin dir)
green in that run. Both zips `unzip -t` clean,
single-entry, single PE (`MZ`) payload each,
PE certificate table empty (unsigned).
Supersedes the deliver-r48 zips from `f28121a`
(single `87eba4ee…` 60,418,354 B, installer
`437d3b09…` 65,127,742 B).

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
