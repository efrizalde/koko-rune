# Deliver r45 — windows zips from green `b744974` CI, bundled kokod `9f61367` — 2026-12-26

CI green at `b7449749d86c5921e89379f551931f1c2443918a`,
the code head of origin/main: run 52008997251,
conclusion `success`. Linux success
21:09:19–21:13:16Z, windows success
21:09:16–21:52:45Z (43m29s). Windows steps all
green: bundled kokod build, previous-kokod build,
koko-rune build, packaging, no-JS/TS/Python zip
gate (`clean: shipped zips hold only the exe /
installer`), bundled-daemon smoke (single +
sidecar), kokod upgrade path (v0.3.2 data ->
bundled pin), silent install/uninstall/reinstall,
artifact upload.

Origin/main head `cf8b560` sits one docs-only
commit above `b744974` (`docs/port-map.md` +1,
`docs/report-r44-merged.md` +128; no code), so the
shipped exe is byte-for-byte the origin/main code.
Its run 52009622016: linux `success`, windows
still `in_progress` (step `Build previous kokod
(v0.3.2) for upgrade smoke`) at 21:54:59Z when
these zips were refreshed from the green `b744974`
artifact — named as such, not presented as a
`cf8b560`-built artifact. Origin/main re-checked
21:54Z, still `cf8b560`.

Bundled kokod is the `9f61367` pin (v0.5.1):
`.github/workflows/ci.yml:151`
`ref: 9f613670ab8d872d1f98acd89bb55fa647772dac`.
Windows smoke log reports
`kokod_pin=9f613670ab8d872d1f98acd89bb55fa647772dac`,
`payload_bytes=88355840`, `mode=spawned-embedded`
(single exe alone) and `mode=spawned-sidecar`
(installer shape), `check-bundle ok` in both,
`upgrade path ok: v0.3.2 data opens under bundled
kokod, token preserved`, installed check-bundle ok,
`app_id=dev.koko.rune`, `available=true`. The pin
string is also present in the extracted
`koko-rune.exe` itself (grep count 1).

## Windows zips refreshed

Artifact `koko-windows` from run 52008997251
downloaded and copied byte-identical (sha256
matched before and after the copy) to:

- `~/workspace/koko-rune-windows-single.zip`
  59,204,854 B, sha256
  `2d5f51963a64334907247808f9ca276e266a250db6eeaf53de08e89a6449cf12`
  — exactly one entry, `koko-rune.exe`
  (150,793,728 B), double-click, bundled kokod
  auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  64,151,482 B, sha256
  `70e70067e477529ff896088e2b07740aaca53488f7010308e6fe78be5bad2849`
  — exactly one entry, `koko-rune-setup.exe`
  (64,685,650 B), per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single-entry, single
PE (`MZ`) payload each, PE certificate table
empty (unsigned). Supersedes the `b5e628e` zips
(bundled kokod `9f61367`): single
`d78b4d4ff4d9dea461bfd3252cfe899dec9e6b52f4a7afbd91102d187d4359da`
(59,069,571 B), installer
`11493209c18c551896ca54ade4abab0ce98adeb0128268ba31b048032bff5322`
(64,035,438 B).

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
