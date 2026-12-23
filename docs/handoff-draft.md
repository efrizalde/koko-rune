# Handoff draft (not sent)

State as of 2026-12-23, round-4 pin+deliver lane. Draft for
the next Grope-facing update; do not send as-is — numbers
below are exact for the named build only and other round-4
lanes may land after it.

- koko main chased: still `dfd123f` (docs-only), no code
  past it. Pin stays 62b5248 (0.4.2) for refs and bundled
  kokod; nothing to re-capture.
- Merged main `b3d40c1` measured vs reference-62b5248:
  18-surface Δ8 mean **94.61%** (5.39 behind, up from
  94.36 at `cb5f133`), per-image 93.87%. Biggest movers:
  tasks 96.37, picker 94.48, palette 94.10. Full table in
  `docs/report-62b5248.md`.
- Windows CI confirmed green: run 51355773798, linux +
  windows both success (bundled-daemon smoke, upgrade
  path, silent install/uninstall included).
- Deliverables refreshed from that CI run:
  `~/workspace/koko-rune-windows-single.zip`
  (52,831,775 bytes, sha256
  `c6b9c18eb40a74582a48a4d6aef0453a4c57bbb5e05a4323d738a74e05e8c7a6`,
  only `koko-rune.exe`, kokod embedded, double-click) and
  `~/workspace/koko-rune-windows-installer.zip`
  (57,777,296 bytes, sha256
  `ae39bdf3e9fc0d6893714cce9ff3222a493e8e0658d2757ce9377dcedcb916e8`,
  only `koko-rune-setup.exe`, per-user, no admin).
- Screenshots refreshed: `parity/*.png` from the same CI
  run (69 snaps, 62 tracked changed).
- Honest catches, one line each: unsigned (SmartScreen may
  warn); Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (91.66), projects
  (92.85), find/terminal (~93.0–93.2).
- Next: parity iteration on dock history/editor, then the
  owed list in `docs/report-62b5248.md`; re-chase the pin
  only when koko main moves with code.
