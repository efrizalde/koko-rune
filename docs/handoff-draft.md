# Handoff (final-ready, not sent)

State as of 2026-12-24, round-9 pin+deliver lane.
Numbers are exact for the named builds only; send
as-is or trim, do not round the pin away.

- Pin chase: koko main is still exactly `49fe014`
  (0.4.3, checked via `git ls-remote` + API) — not
  past it — so refs and bundled kokod stay pinned
  there; no bump owed. Re-chase the moment main
  moves past 49fe014 with code.
- Merged main `f5a3303` measured vs
  reference-49fe014: 18-surface Δ8 mean **95.58%**
  (95.5827, 4.4173 behind, up from 95.3900 at
  `64764b7` on same refs), per-image 95.09%
  (95.0867, 4.9133 behind). Full table in
  `docs/report-49fe014.md`.
- CI 51452024429 (`f5a3303`) linux green; snaps
  refreshed into `parity/*.png` (69 PNGs, 56 tracked
  changed), eye-checked sidebar/picker/dock-editor
  — v1-like, no breakage, dock editor/history text
  AA is the remaining tell. Windows job for
  `f5a3303` still in progress at write time.
- Windows zips refreshed and verified from the
  latest windows-green ancestor `64764b7` (CI
  51443452796, linux + windows green), byte-identical
  to its `koko-windows` artifact, single-entry,
  `unzip -t` clean:
  `~/workspace/koko-rune-windows-single.zip`
  53,500,318 B sha256
  `e1e1e92f5fef1fbff0becc8945bf687d5d33c042aa62988b620f0b489af0149a`
  (exactly `koko-rune.exe`, double-click, bundled
  kokod 49fe014, own KokoRune data/port/token, v1
  untouched);
  `~/workspace/koko-rune-windows-installer.zip`
  58,277,924 B sha256
  `b98b6212218c76e5ba642f38f401ea206c835a790bd188ad00bd3e50b44169a5`
  (exactly `koko-rune-setup.exe`, per-user, no
  admin). Do not present these as the `f5a3303`
  build; refresh again once its windows job is green.
- Honest catches: unsigned (SmartScreen may warn);
  Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (93.60, editor
  tab 92.42), terminal (94.24), projects (94.25),
  find (94.37), transcript (94.77).
- Next: zip refresh from `f5a3303` when windows
  green, parity iteration on dock editor/history,
  then owed list in `docs/report-49fe014.md`.
