# Deliver r46 — windows zips from green `45cafa5` CI, bundled kokod `7d6028d` — 2026-12-27

Latest `efrizalde/koko` main re-verified at lane
start, mid-wait and at refresh (00:35Z):
`7d6028db3a54f758dffb2b936c56197fc121367b`
(v0.5.1) — unmoved past the pin. No delta audit,
pin bump or refs re-capture owed; pin, refs and
bundled kokod are all `7d6028d`, so the r45 merged
parity (96.3308% mean / 96.0244% per-image vs
`7d6028d` refs, `docs/report-r45-merged.md`) is
current-pin, not stale. No new parity number
claimed here.

CI green at `45cafa558c99de1e5fd81054413a2a7c5ffe406a`,
the r45 merged head: run 52024287422, conclusion
`success`. Linux success 23:22:26–23:26:51Z,
windows success 23:22:22Z–00:34:09Z (slow runner:
bundled kokod build 23:24:09–23:54:52Z, previous
kokod 23:54:52–00:22:03Z, exe 00:22:03–00:29:15Z).
Windows steps all green: bundled kokod build,
previous-kokod build, koko-rune build, packaging,
no-JS/TS/Python zip gate (`clean: shipped zips hold
only the exe / installer`), bundled-daemon smoke
(single + sidecar), kokod upgrade path (v0.3.2 data
-> bundled pin), silent install/uninstall/reinstall,
artifact upload.

Origin/main head `09a1116` sits one docs-only
commit above `45cafa5` (`docs/report-r45-merged.md`
+ `docs/port-map.md`; no code), so the shipped exe
is byte-for-byte the origin/main code. Its run
52026543805: linux `success`, windows still
`in_progress` (bundled kokod build) when these
zips were refreshed from the green `45cafa5`
artifact — named as such, not presented as a
`09a1116`-built artifact. Origin/main re-checked
00:35Z, still `09a1116`. This is the first green
windows CI artifact at/after `45cafa5`.

Bundled kokod is the `7d6028d` pin (v0.5.1):
`src/bundle.rs:56` `KOKOD_PIN` and
`.github/workflows/ci.yml:151` checkout ref both
`7d6028db3a54f758dffb2b936c56197fc121367b`.
Windows smoke log reports
`kokod_pin=7d6028db3a54f758dffb2b936c56197fc121367b`,
`payload_bytes=89105408`, `mode=spawned-embedded`
(single exe alone) and `mode=spawned-sidecar`
(installer shape), `check-bundle ok` in both,
`upgrade path ok: v0.3.2 data opens under bundled
kokod, token preserved`, installed check-bundle ok,
`app_id=dev.koko.rune`, `available=true`. CI
`Get-FileHash` hashes match the downloaded zips
exactly. The pin string is also present in the
extracted `koko-rune.exe` itself (grep count 1).

## Windows zips refreshed

Artifact `koko-windows` (124,803,757 B) from run
52024287422 downloaded and copied byte-identical
(sha256 matched CI log, download and copy) to:

- `~/workspace/koko-rune-windows-single.zip`
  60,018,176 B, sha256
  `456399403fe67ee82aef9751549fe58bf8c846c20ee7fd13717bc3b26222f5e6`
  — exactly one entry, `koko-rune.exe`
  (152,949,248 B), double-click, bundled kokod
  auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  64,868,109 B, sha256
  `c0ddda9b3310434493a368dae5890df6e452d9c7adea3b10d9f6817c8c78571f`
  — exactly one entry, `koko-rune-setup.exe`
  (65,401,322 B), per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single-entry, single
PE (`MZ`) payload each, PE certificate table
empty (unsigned). Supersedes the `b744974` zips
(bundled kokod `9f61367`): single
`2d5f51963a64334907247808f9ca276e266a250db6eeaf53de08e89a6449cf12`
(59,204,854 B), installer
`70e70067e477529ff896088e2b07740aaca53488f7010308e6fe78be5bad2849`
(64,151,482 B) — those are no longer on disk and
must not be quoted as current.

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
