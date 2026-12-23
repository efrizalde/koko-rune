# Handoff draft (not sent)

State as of 2026-12-24, round-7 pin+deliver lane
(round-6 numbers re-verified; zip refresh still
blocked, see below).
Draft for the next Grope-facing update; do not send
as-is — numbers are exact for the named build only.

- Pin chase: koko main is still exactly `49fe014`
  (0.4.3) — not past it — so refs and bundled kokod
  stay pinned there; no bump owed. Re-chase the
  moment main moves past 49fe014 with code.
- Merged main `8c217f0` measured vs
  reference-49fe014: 18-surface Δ8 mean **95.11%**
  (95.1131, 4.89 behind, up from 94.93 at `bb9b596`
  on same refs), per-image 94.60% (94.6035, 5.40
  behind). Full table in `docs/report-49fe014.md`.
- CI 51430795266 linux green; snaps refreshed into
  `parity/*.png` (69 PNGs, 62 tracked changed),
  eye-checked sidebar/dock-editor/picker/history —
  v1-like, no breakage, dock editor/history text AA
  is the remaining tell.
- Windows zips NOT yet refreshed: GitHub API rate
  limit (403) hit again in round 7 on the first CI
  call (pin check just before it: koko main still
  exactly 49fe014); hard stop, no further API calls.
  Windows-green for CI 51430795266 / current main
  remains unverified. Zips on disk are
  still round-5 `bb9b596` (CI 51413059557). Owed
  after rate-limit reset: confirm windows green,
  download `koko-windows`, replace
  `~/workspace/koko-rune-windows-single.zip` +
  `-installer.zip`, verify single-entry/unzip -t,
  record size/sha256 in report + here. Do not send
  the stale zips as the `8c217f0` build.
- Honest catches: unsigned (SmartScreen may warn);
  Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (93.08, editor
  tab 92.06), projects (93.80), terminal (93.92).
- Next: zip refresh above, parity iteration on dock
  editor/history, then owed list in
  `docs/report-49fe014.md`.
