# Round67 deliver — windows zips from green CI `873c5b9`

Build head: `873c5b94b6d8f1a2c465bcdf0dae9778db2de627`
on `main`. Judge/pin = bundled kokod: koko main
`4dcaca7d27cb1a14bde82e59d8db4e7be95eefda` (v0.5.8),
re-checked latest at delivery time. No parity
re-measure in this lane; no device test yet — not
release-ready on this record alone.

## CI

- Run `53006101787` on `873c5b9`: completed success,
  finished 2026-12-31T18:33Z.
- Artifacts: `koko-windows` (id `18351521594`,
  134,417,706 B) and `snaps` (id `18347760711`,
  23,632,172 B). Windows zips taken from
  `koko-windows` only.

## Windows zips refreshed

Downloaded from run `53006101787`, verified before
replacing, copied over:

- `~/workspace/koko-rune-windows-single.zip`
  64,739,550 B, sha256
  `4aac7814ea0f46f4b349a5478db679de4205cd4eb005cd12d6bfb2fd2068ab12`
  — exactly one entry `koko-rune.exe`
  (167,287,808 B, sha256
  `6f299a369d54ea385728e2a2e5e315b2fd4f9d1469d2ad9a6412d827bd63061d`),
  `unzip -t` clean, PE32+ GUI x86-64, cert table
  empty (unsigned, SmartScreen expected), full pin
  string `4dcaca7d27cb1a14bde82e59d8db4e7be95eefda`
  present in exe bytes, old `44e1640` pin absent.
  Double-click, bundled kokod `4dcaca7` v0.5.8
  auto-started, own KokoRune data/port/token,
  v1 `~/.koko` never read.
- `~/workspace/koko-rune-windows-installer.zip`
  69,773,305 B, sha256
  `0747111f4a37719b0d9265054ac18c3c34c663d36bdeca46cfcf25b00dd425ea`
  — exactly one entry `koko-rune-setup.exe`
  (70,305,191 B, sha256
  `bee0640b7b217e50d41e72b3937a3367835e439ccc455d849eb864d1ee2048eb`),
  `unzip -t` clean, PE32 GUI, cert table empty
  (unsigned).

Byte-identical to the zips already on disk at lane
start (same sizes and sha256) — re-downloaded from
the green run and re-verified rather than trusting
the files on disk. No other copies kept.
