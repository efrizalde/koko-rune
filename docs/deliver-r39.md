# Deliver r39: windows zips refreshed — 2026-12-26

Windows zips refreshed from green main CI run
51917298275 on `aa1a9a0103e7cd078fb8f501c063e594443cbed0`
(merge(r38): feat/palschat-r38 lane into main; completed
success, linux + windows; windows 2026-12-26T07:45:12Z
to 08:52:01Z). Artifact `koko-windows` downloaded and
copied byte-identical to the workspace zips below
(sha256 matched the downloaded artifact files).

Latest efrizalde/koko main re-verified
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (v0.5.0)
at lane start and end; bundled kokod is built in CI
from that same pin (.github/workflows/ci.yml).

- `~/workspace/koko-rune-windows-single.zip`
  57,818,243 B, sha256
  `711fc6a350bf1b126f5332d0b2ec5f7381949a4372a5b7195ef8b55acc9d3be6`
  — exactly `koko-rune.exe` (146,778,624 B), double-click,
  bundled kokod auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  63,013,664 B, sha256
  `2d50a66dd0a65b8d5159a247ac5175161fa34d80f0c3df3fa955507a8af806cd`
  — exactly `koko-rune-setup.exe` (63,547,392 B),
  per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single PE (`MZ`) payload each.
Supersedes the previous workspace zips (single
`80afa6e4…`, installer `88e3ac75…`).

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
