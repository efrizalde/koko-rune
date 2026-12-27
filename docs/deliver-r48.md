# Deliver r48 — windows zips from green `f28121a` CI, bundled kokod `7d6028d` — 2026-12-27

Latest `efrizalde/koko` main re-verified at lane
start (~03:35Z) and at refresh (04:26Z):
`7d6028db3a54f758dffb2b936c56197fc121367b`
(v0.5.1) — unmoved past the pin. No delta audit,
pin bump or refs re-capture owed; pin, refs and
bundled kokod are all `7d6028d`, so the r47 merged
parity (96.3685% mean / 96.0610% per-image vs
`7d6028d` refs, `f28121a`) is current-pin, not
stale. No new parity number claimed here.

CI green at `f28121a35c5c2121456e3f807991eabd05b1aab3`,
the origin/main head itself (docs-only commit over
the r47 code head `d846233`): run 52050808070
(`merge/r47` push of the same sha), conclusion
`success`. Linux success 03:29:41–03:33:41Z,
windows success 03:29:37–04:20:22Z (bundled kokod
build 03:30:59–03:50:46Z, previous kokod
03:50:46–04:08:05Z, exe 04:08:05–04:17:12Z).
The duplicate `main`-branch runs for `d846233`
(52049780056) and `f28121a` (52050807520) were
still `in_progress` when 52050808070 finished
green first, so the zips are the `f28121a`-built
artifact — the exact origin/main code, no
docs-only caveat needed. Origin/main re-checked
04:26Z, still `f28121a`.
Windows steps all green: bundled kokod build,
previous-kokod build, koko-rune build, packaging,
no-JS/TS/Python zip gate (`clean: shipped zips hold
only the exe / installer`), bundled-daemon smoke
(single + sidecar), kokod upgrade path (v0.3.2 data
-> bundled pin), silent install/uninstall/reinstall,
artifact upload.

Bundled kokod is the `7d6028d` pin (v0.5.1):
`src/bundle.rs:56` `KOKOD_PIN` and
`.github/workflows/ci.yml:155` checkout ref both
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
`koko-rune.exe` inside the single zip itself
(streamed grep count 1).

## Windows zips refreshed

Artifact `koko-windows` (125,464,570 B) from run
52050808070 downloaded and copied byte-identical
(sha256 matched CI log, download and copy) to:

- `~/workspace/koko-rune-windows-single.zip`
  60,418,354 B, sha256
  `87eba4ee012d45062a6bcc5074abe815f7acb79c6dc93c0c8e6b15e31001c764`
  — exactly one entry, `koko-rune.exe`
  (154,118,144 B), double-click, bundled kokod
  auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  65,127,742 B, sha256
  `437d3b096f3cf51819ab06c1088cc31750811aa6eac0e083215097c15bf91970`
  — exactly one entry, `koko-rune-setup.exe`
  (65,660,927 B), per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single-entry, single
PE (`MZ`) payload each, PE certificate table
empty (unsigned). Supersedes the `1b48e1e` zips
(bundled kokod `7d6028d`): single
`45d1e52f1d13ce449190a0e60cd4d50f7f608f92b18756778a1536b1e7f8cb36`
(60,160,778 B), installer
`9ae6c14086363ced14a0e8e876b341150e67fdbda5fcf2d1cde8f2216550a785`
(64,935,811 B) — those are no longer on disk and
must not be quoted as current.

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
