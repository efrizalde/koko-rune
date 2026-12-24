# Handoff (final-ready, not sent)

State as of 2026-12-24, round-10 pin+deliver lane.
Numbers are exact for the named builds only; send
as-is or trim, do not round the pin away.

- Pin chase: koko main is still exactly `49fe014`
  (0.4.3, checked via `git ls-remote` + API) \u2014 not
  past it \u2014 so refs and bundled kokod stay pinned
  there; no bump owed. Re-chase the moment main
  moves past 49fe014 with code.
- Merged main `c7ba18e` measured vs
  reference-49fe014: 18-surface \u03948 mean **95.82%**
  (95.8154, 4.1846 behind, up from 95.5827 at
  `f5a3303` on same refs), per-image 95.34%
  (95.3421, 4.6579 behind). Full table in
  `docs/report-49fe014.md`.
- CI 51461594559 (`c7ba18e`) linux + windows both
  green; snaps refreshed into `parity/*.png` (69
  PNG artifact, 62 tracked copied, 48 changed),
  eye-checked sidebar/picker/dock-editor \u2014 v1-like,
  no breakage, dock editor/history text AA is the
  remaining tell.
- Windows zips refreshed and verified from the
  `c7ba18e` `koko-windows` artifact (CI
  51461594559, the measured build itself),
  byte-identical to the artifact, single-entry,
  `unzip -t` clean:
  `~/workspace/koko-rune-windows-single.zip`
  53,654,138 B sha256
  `9cecf9bd821a4a7ce9dcc81e84c135a2e24873615d2d90f6d87c6bb3357a2227`
  (exactly `koko-rune.exe`, double-click, bundled
  kokod 49fe014, own KokoRune data/port/token, v1
  untouched);
  `~/workspace/koko-rune-windows-installer.zip`
  58,354,887 B sha256
  `425871e749f75e89c46599b8b51975393415ae2b8784cb3d5f3441e7e375f484`
  (exactly `koko-rune-setup.exe`, per-user, no
  admin).
- Honest catches: unsigned (SmartScreen may warn);
  Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (93.92, editor
  tab 92.73), terminal (94.58), find (94.68),
  projects (94.75), transcript (95.08).
- Next: parity iteration on dock editor/history,
  re-chase pin if koko main moves past 49fe014,
  then owed list in `docs/report-49fe014.md`.
