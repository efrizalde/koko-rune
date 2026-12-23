# Handoff draft (not sent)

State as of 2026-12-24, round-5 pin+deliver lane. Draft
for the next Grope-facing update; do not send as-is —
numbers below are exact for the named build only and
later lanes may land after it.

- koko main chased past `dfd123f`: it moved with code
  to `49fe014` (0.4.3, verified still main at report
  time), so the pin was bumped — refs re-captured at
  49fe014, bundled kokod pin moved with it, desktop
  delta (changes multi-select, result-unknown rows,
  terminal exit marks, schedules hidden-runs note, find
  visible-count) ported and merged.
- Merged main `bb9b596` measured vs
  reference-49fe014: 18-surface Δ8 mean **94.93%**
  (5.07 behind, up from 94.66 at the pin bump on the
  same refs), per-image 94.30% (5.70 behind). Full
  table in `docs/report-49fe014.md`.
- Windows CI confirmed green: run 51413059557, linux +
  windows both success (bundled kokod 49fe014,
  bundled-daemon smoke, upgrade path, silent
  install/uninstall included).
- Deliverables refreshed from that CI run:
  `~/workspace/koko-rune-windows-single.zip`
  (53,310,150 bytes, sha256
  `666de55333285e7abbe3d8463559bf036c9e3c82315ac0ee6b94f3b49f121adc`,
  only `koko-rune.exe`, kokod embedded, double-click)
  and `~/workspace/koko-rune-windows-installer.zip`
  (58,136,877 bytes, sha256
  `b647f09ea7c09402a68a523c99b225d70d3612f227468c5f2614fbbf029cceb3`,
  only `koko-rune-setup.exe`, per-user, no admin).
- Screenshots refreshed: `parity/*.png` from the same
  CI run (69 snaps, 62 tracked changed).
- Honest catches, one line each: unsigned (SmartScreen
  may warn); Grope's Windows device test still zero,
  so not release-ready; worst surfaces dock (92.40,
  history tab 89.29), projects (93.74), terminal
  (93.89).
- Next: parity iteration on dock history/editor, then
  the owed list in `docs/report-49fe014.md`; re-chase
  the pin the moment koko main moves past 49fe014.
