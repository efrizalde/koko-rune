# Handoff (final, round 12)

Full handoff for Opus: `docs/handoff-opus.md`.
Numbers below are exact for the named build only;
do not round the pin away.

- Pin chase: koko main is still exactly `49fe014`
  (0.4.3, checked via `git ls-remote` + API) — not
  past it — so refs and bundled kokod stay pinned
  there; no bump owed. Re-chase the moment main
  moves past 49fe014 with code.
- Merged main `0a4badf` measured vs
  reference-49fe014: 18-surface Δ8 mean **95.95%**
  (95.9492, 4.0508 behind, up from 95.9246 at
  `77d76f3` on same refs), per-image 95.46%
  (95.4646, 4.5354 behind). Full table in
  `docs/report-49fe014.md`.
- CI 51505406695 (`0a4badf`) linux + windows green;
  snaps refreshed into `parity/*.png` (69 PNG
  artifact, 62 tracked byte-identical, 56 changed),
  eye-checked sidebar/picker/dock-editor — v1-like,
  no breakage, dock editor/history text AA is the
  remaining tell.
- Windows zips refreshed and verified from
  `0a4badf` itself (`koko-windows` artifact, CI
  51505406695), byte-identical to the artifact,
  single-entry, `unzip -t` clean:
  `~/workspace/koko-rune-windows-single.zip`
  53,806,074 B sha256
  `9106c1096a8afbdae3047c19e575c492d6a7afb929b9b55eaad5c4edddd14d25`
  (exactly `koko-rune.exe`, double-click, bundled
  kokod 49fe014, own KokoRune data/port/token, v1
  untouched);
  `~/workspace/koko-rune-windows-installer.zip`
  58,495,437 B sha256
  `573aae72c8daa598cff58f4222a193fd709c65758d6b0384cbab25953d787050`
  (exactly `koko-rune-setup.exe`, per-user, no
  admin).
- Honest catches: unsigned (SmartScreen may warn);
  Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (94.01, editor
  tab 92.96), terminal (94.64), find (94.70),
  projects (94.78), transcript (95.10).
- In flight, not in this build/zips: round-12 lanes
  `feat/dock-hist-editor-r12`,
  `feat/term-find-proj-r12`, `feat/parity-sweep12`.
- Next: merge round-12 lanes, re-measure + re-zip
  from new main, parity iteration on dock
  editor/history, re-chase pin if koko main moves
  past 49fe014, then owed list in
  `docs/handoff-opus.md`.
