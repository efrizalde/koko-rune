# Deliver r47 — windows zips from green `1b48e1e` CI, bundled kokod `7d6028d` — 2026-12-27

Latest `efrizalde/koko` main re-verified at lane
start (01:19Z) and at refresh (02:13Z):
`7d6028db3a54f758dffb2b936c56197fc121367b`
(v0.5.1) — unmoved past the pin. No delta audit,
pin bump or refs re-capture owed; pin, refs and
bundled kokod are all `7d6028d`, so the r46 merged
parity (96.3334% mean / 96.0267% per-image vs
`7d6028d` refs, `docs/report-r46-merged.md`) is
current-pin, not stale. No new parity number
claimed here.

CI green at `1b48e1ea1e10433ff6b0aac6e00e8ff5c7a7ac11`,
the origin/main head itself (docs-only commit over
the r46 code head `0f28fc3`): run 52036963506,
conclusion `success`. Linux success
01:17:48–01:22:09Z, windows success
01:17:43–02:11:13Z (slow runner: bundled kokod
build 01:19:27–01:43:07Z, previous kokod
01:43:07–02:03:59Z, exe 02:03:59–02:09:24Z).
The `0f28fc3` run 52036366103 was still
`in_progress` (previous-kokod build) when the
`1b48e1e` run finished green first, so the zips
are the `1b48e1e`-built artifact — the exact
origin/main code, no docs-only caveat needed.
Origin/main re-checked 02:13Z, still `1b48e1e`.
Windows steps all green: bundled kokod build,
previous-kokod build, koko-rune build, packaging,
no-JS/TS/Python zip gate (`clean: shipped zips hold
only the exe / installer`), bundled-daemon smoke
(single + sidecar), kokod upgrade path (v0.3.2 data
-> bundled pin), silent install/uninstall/reinstall,
artifact upload.

Bundled kokod is the `7d6028d` pin (v0.5.1):
`src/bundle.rs:56` `KOKOD_PIN` and
`.github/workflows/ci.yml:153` checkout ref both
`7d6028db3a54f758dffb2b936c56197fc121367b`.
Windows smoke log reports
`kokod_pin=7d6028db3a54f758dffb2b936c56197fc121367b`,
`payload_bytes=89105408`, `mode=spawned-embedded`
(single exe alone) and `mode=spawned-sidecar`
(installer shape), `check-bundle ok` in both,
`upgrade path ok: v0.3.2 data opens under bundled
kokod, token preserved`, installed check-bundle ok.
CI `Get-FileHash` hashes match the downloaded zips
exactly. The pin string is also present in the
extracted `koko-rune.exe` itself (grep count 1).

## Windows zips refreshed

Artifact `koko-windows` (125,014,107 B) from run
52036963506 downloaded and copied byte-identical
(sha256 matched CI log, download and copy) to:

- `~/workspace/koko-rune-windows-single.zip`
  60,160,778 B, sha256
  `45d1e52f1d13ce449190a0e60cd4d50f7f608f92b18756778a1536b1e7f8cb36`
  — exactly one entry, `koko-rune.exe`
  (153,446,400 B), double-click, bundled kokod
  auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  64,935,811 B, sha256
  `9ae6c14086363ced14a0e8e876b341150e67fdbda5fcf2d1cde8f2216550a785`
  — exactly one entry, `koko-rune-setup.exe`
  (65,469,580 B), per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single-entry, single
PE (`MZ`) payload each, PE certificate table
empty (unsigned). Supersedes the `45cafa5` zips
(bundled kokod `7d6028d`): single
`456399403fe67ee82aef9751549fe58bf8c846c20ee7fd13717bc3b26222f5e6`
(60,018,176 B), installer
`c0ddda9b3310434493a368dae5890df6e452d9c7adea3b10d9f6817c8c78571f`
(64,868,109 B) — those are no longer on disk and
must not be quoted as current.

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
