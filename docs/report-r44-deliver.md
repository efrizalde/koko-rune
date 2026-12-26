# Deliver r44 — windows zips from green `b5e628e` CI, bundled kokod `9f61367` — 2026-12-26

CI green at the r44 base itself, not an ancestor:
run 51988472001 on
`b5e628e27e8d8e205eb8a95a3845337501e4ca9c`
(origin/main at lane start and re-checked after
the run; unchanged), conclusion `success`.
Linux success 18:16:45–18:21:05Z, windows success
18:16:41–19:10:57Z (54m16s). Windows steps all
green: bundled kokod build, previous-kokod build,
koko-rune build, packaging, no-JS/TS/Python zip
gate, bundled-daemon smoke (single + sidecar),
kokod upgrade path (v0.3.2 data -> bundled pin),
silent install/uninstall, artifact upload.

Bundled kokod is the `9f61367` pin (v0.5.1):
`.github/workflows/ci.yml:151`
`ref: 9f613670ab8d872d1f98acd89bb55fa647772dac`,
and the windows job log reports
`kokod_pin=9f613670ab8d872d1f98acd89bb55fa647772dac`,
`payload_bytes=88355840`, `mode=spawned-embedded`
(single exe alone) and `mode=spawned-sidecar`
(installer shape), `check-bundle ok` in both,
plus `upgrade path ok`. First shipped zips whose
bundled kokod is `9f61367`, not `6b5042c` — named
as such.

## Windows zips refreshed

Artifact `koko-windows` from run 51988472001
downloaded and copied byte-identical (sha256
matched before and after the copy; installer hash
also matches the `Get-FileHash` line in the CI
log) to:

- `~/workspace/koko-rune-windows-single.zip`
  59,069,571 B, sha256
  `d78b4d4ff4d9dea461bfd3252cfe899dec9e6b52f4a7afbd91102d187d4359da`
  — exactly one entry, `koko-rune.exe`
  (150,322,176 B), double-click, bundled kokod
  auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  64,035,438 B, sha256
  `11493209c18c551896ca54ade4abab0ce98adeb0128268ba31b048032bff5322`
  — exactly one entry, `koko-rune-setup.exe`
  (64,569,360 B), per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single-entry, single
PE (`MZ`) payload each, PE certificate table
empty (unsigned). Supersedes the `fa2fe81` zips
(bundled kokod `6b5042c`): single
`a9955d630ff5fe5adb25333a49d74c958c0be236f8c8c751a2cdcfb9feb96226`
(58,880,389 B), installer
`93bbf5990df27507fad2002f162619e87140d5c5a9d13425ad2bef5bf3d8e81e`
(63,835,811 B).

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
