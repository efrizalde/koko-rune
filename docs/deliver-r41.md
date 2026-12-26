# Deliver r41: windows zips refreshed — 2026-12-26

Windows zips refreshed from green main CI run
51943787576 on `ef3c807c9c3f407a9010eb1e88ec2893e50694ad`
(docs(report): r40 merged; completed success, linux +
windows; windows 2026-12-26T11:52:37Z to 12:59:41Z).
Artifact `koko-windows` downloaded and copied
byte-identical to the workspace zips below (sha256
matched the downloaded artifact files).

Latest efrizalde/koko main re-verified
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (v0.5.0);
bundled kokod is built in CI from that same pin
(.github/workflows/ci.yml `ref: 6b5042c…`).

- `~/workspace/koko-rune-windows-single.zip`
  58,228,206 B, sha256
  `9da06209d331da0def7780b0b7920c0d7fb9ab1c750eaad25900ea03eef9c1a8`
  — exactly `koko-rune.exe` (148,222,464 B), double-click,
  bundled kokod auto-started, own KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  63,309,598 B, sha256
  `39b92c81ab538de39089fabbbd1d0e6d13cc053ba934a6819afdd3b968744bff`
  — exactly `koko-rune-setup.exe` (63,843,269 B),
  per-user Inno Setup, no admin.

Both zips `unzip -t` clean, single PE (`MZ`) payload each,
PE certificate table empty (unsigned).
Supersedes the previous workspace zips (single
`39bd4225…`, installer `9b4b19f3…`, from `885522e`).

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
