# Handoff draft (not sent)

State as of 2026-12-24, round-8 pin+deliver lane.
Draft for the next Grope-facing update; do not send
as-is — numbers are exact for the named build only.

- Pin chase: koko main is still exactly `49fe014`
  (0.4.3, checked via `git ls-remote`) — not past
  it — so refs and bundled kokod stay pinned there;
  no bump owed. Re-chase the moment main moves past
  49fe014 with code.
- Merged main `64764b7` measured vs
  reference-49fe014: 18-surface Δ8 mean **95.39%**
  (95.3900, 4.61 behind, up from 95.1131 at
  `8c217f0` on same refs), per-image 94.88%
  (94.8815, 5.12 behind). Full table in
  `docs/report-49fe014.md`.
- CI 51443452796 (`64764b7`) linux green; snaps
  refreshed into `parity/*.png` (69 PNGs, 54 tracked
  changed), eye-checked sidebar/picker/dock-editor
  — v1-like, no breakage, dock editor/history text
  AA is the remaining tell. Windows job for
  `64764b7` still in progress at write time.
- Windows zips refreshed and verified: CI
  51430795266 at `8c217f0` completed success
  (linux + windows green). Zips on disk are that
  build, byte-identical to its `koko-windows`
  artifact, single-entry, `unzip -t` clean:
  `~/workspace/koko-rune-windows-single.zip`
  53,442,969 B sha256
  `60baa5c7d6b4c61f7e873dca0f29cb5b5b4900dd92425720676728f2d9ae3979`
  (exactly `koko-rune.exe`);
  `~/workspace/koko-rune-windows-installer.zip`
  58,228,489 B sha256
  `c715f2bae6c9942c870db6e0fb654ac2d0b9c6ee2570d9c0a16c10759701290e`
  (exactly `koko-rune-setup.exe`). Bundled kokod
  49fe014, own KokoRune data/port/token. Do not
  present these as the `64764b7` build; refresh
  again once its windows job is green.
- Honest catches: unsigned (SmartScreen may warn);
  Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (93.36, editor
  tab 92.27), settings-general (94.06), terminal
  (94.10), projects (94.12).
- Next: zip refresh from `64764b7`/later main when
  windows green, parity iteration on dock
  editor/history, then owed list in
  `docs/report-49fe014.md`.
