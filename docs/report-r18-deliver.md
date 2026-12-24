# Round 18 deliver: windows zips from 84e7b0e

Workspace zips refreshed again from green main CI
51577830126 at `84e7b0e` (linux + windows success,
bundled kokod `8b581ff` v0.4.4), superseding the
`5511162` pair recorded in report-r17-merge.md.
Newer main runs (dacbbc6 onward) were still building
at refresh time (2026-12-24 ~19:41 WIB); re-refresh
from the first green windows CI at/after `d7c3d4e`.

- `~/workspace/koko-rune-windows-single.zip`
  54,004,328 B sha256
  `005f4357ff8211b23ce2784c42d95b8e7f68370903fd024c887b90e72f26078c`
  (single entry `koko-rune.exe` 137,084,928 B)
- `~/workspace/koko-rune-windows-installer.zip`
  58,632,804 B sha256
  `95e11491bb77784eea3689b050178168b72ebbabe7284816ccad1cb9f02470fc`
  (single entry `koko-rune-setup.exe` 59,167,345 B)

Both zip CRC checks clean. Note: efrizalde/koko main
moved to `93f0ef2` (2026-12-24 12:27 UTC) during this
lane; pin/refs/bundled kokod still `8b581ff`, delta
audit owed. Unsigned (SmartScreen may warn), Grope
device test still zero, not release-ready.
