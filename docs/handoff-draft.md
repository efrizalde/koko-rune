# Handoff draft (not sent)

State as of 2026-12-23, round-3 pin+deliver lane. Draft for
the next Grope-facing update; do not send as-is — numbers
below are exact for the named build only and other round-3
lanes may land after it.

- koko main chased: still `dfd123f` (docs-only), no code
  past it. Pin stays 62b5248 (0.4.2) for refs and bundled
  kokod; nothing to re-capture.
- Merged main `cb5f133` measured vs reference-62b5248:
  18-surface Δ8 mean **94.36%** (5.64 behind, up from
  94.07 at `2537f3c`), per-image 93.65%. No surface went
  down. Full table in `docs/report-62b5248.md`.
- Windows CI confirmed green: run 51325269934, linux +
  windows both success (bundled-daemon smoke, upgrade
  path, silent install/uninstall included).
- Deliverables refreshed from that CI run:
  `~/workspace/koko-rune-windows-single.zip`
  (52,703,382 bytes, sha256
  `b62b115260583169cf96258fc6062144f978684d7405a41036e225e24023519b`,
  only `koko-rune.exe`, kokod embedded, double-click) and
  `~/workspace/koko-rune-windows-installer.zip` (57,667,415
  bytes, sha256
  `100926a77d942eb2415d84d0c2b55e3152b529cdd1ca2158e0bb3aa725721c60`,
  only `koko-rune-setup.exe`, per-user, no admin).
- Screenshots refreshed: `parity/*.png` from the same CI
  run (69 snaps, 60 tracked changed).
- Honest catches, one line each: unsigned (SmartScreen may
  warn); Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (91.53), projects
  (92.73), terminal/find/palette (~92.8–93.2).
- Next: parity iteration on dock history/editor, then the
  owed list in `docs/report-62b5248.md`; re-chase the pin
  only when koko main moves with code.
