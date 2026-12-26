# Deliver r40: windows zips refreshed — 2026-12-26

Windows zips refreshed from green main CI run
51932924890 on `885522e0354fe0f188bc6f57c61068e275545675`
(fix(pals): export reconcile gate fixes; completed
success, linux + windows; windows 2026-12-26T10:11:51Z
to 11:19:40Z). Artifact `koko-windows` downloaded and
copied byte-identical to the workspace zips below
(sha256 matched the downloaded artifact files).

Latest efrizalde/koko main re-verified
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (v0.5.0)
at lane start and end; bundled kokod is built in CI
from that same pin (.github/workflows/ci.yml).

- `~/workspace/koko-rune-windows-single.zip`
  58,104,221 B, sha256
  `39bd42258a1f616c62175fa5ff29981f324afd2b6249f970fb1f393eb76fca45`
  — exactly `koko-rune.exe` (147,749,888 B), double-click,
  bundled kokod auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  63,233,004 B, sha256
  `9b4b19f31414aba830c0399635cdd6c34bf5eeffa95b88454f321ba07a097127`
  — exactly `koko-rune-setup.exe` (63,766,667 B),
  per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single PE (`MZ`) payload each,
PE certificate table empty (unsigned).
Supersedes the previous workspace zips (single
`711fc6a3…`, installer `2d50a66d…`, from `aa1a9a0`).

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
