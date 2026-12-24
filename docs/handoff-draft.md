# Handoff (final-ready, not sent)

State as of 2026-12-24, round-11 pin+deliver lane.
Numbers are exact for the named builds only; send
as-is or trim, do not round the pin away.

- Pin chase: koko main is still exactly `49fe014`
  (0.4.3, checked via `git ls-remote` + API) — not
  past it — so refs and bundled kokod stay pinned
  there; no bump owed. Re-chase the moment main
  moves past 49fe014 with code.
- Merged main `77d76f3` measured vs
  reference-49fe014: 18-surface Δ8 mean **95.92%**
  (95.9246, 4.0754 behind, up from 95.8154 at
  `c7ba18e` on same refs), per-image 95.44%
  (95.4429, 4.5571 behind). Full table in
  `docs/report-49fe014.md`.
- CI 51489506290 (`77d76f3`) linux green, windows
  still in progress at write time (started
  02:13:51Z); snaps refreshed into `parity/*.png`
  (69 PNG artifact, 62 tracked changed),
  eye-checked sidebar/picker/dock-editor — v1-like,
  no breakage, dock editor/history text AA is the
  remaining tell.
- Windows zips refreshed and verified from the
  latest windows-green ancestor `89bfa60`
  `koko-windows` artifact (CI 51481958952, linux +
  windows green), byte-identical to the artifact,
  single-entry, `unzip -t` clean:
  `~/workspace/koko-rune-windows-single.zip`
  53,679,085 B sha256
  `5176a32fa980812d8f08d1a297b1d662c6e3a6d9c84731ad4a593edfc1f5c58e`
  (exactly `koko-rune.exe`, double-click, bundled
  kokod 49fe014, own KokoRune data/port/token, v1
  untouched);
  `~/workspace/koko-rune-windows-installer.zip`
  58,408,160 B sha256
  `90424bfd2684d3972a044c7440ccafb43b40b0f7964f4023d0710f71dfe786d7`
  (exactly `koko-rune-setup.exe`, per-user, no
  admin). Zip refresh from `77d76f3` owed once its
  windows job is green — these zips predate the
  round-11 dock/owed merges.
- Honest catches: unsigned (SmartScreen may warn);
  Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (94.00, editor
  tab 92.95), terminal (94.60), find (94.70),
  projects (94.78), transcript (95.10).
- Next: zip refresh when `77d76f3` windows lands,
  parity iteration on dock editor/history,
  re-chase pin if koko main moves past 49fe014,
  then owed list in `docs/report-49fe014.md`.
