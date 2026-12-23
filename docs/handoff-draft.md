# Handoff draft (not sent)

State as of 2026-12-23, round-2 pin+measure lane. Draft for
the next Grope-facing update; do not send as-is — numbers
below are exact for the named build only and other round-2
lanes may land after it.

- koko main chased: still `dfd123f` (docs-only), no code
  past it. Pin stays 62b5248 (0.4.2) for refs and bundled
  kokod; nothing to re-capture.
- Merged main `2537f3c` measured vs reference-62b5248:
  18-surface Δ8 mean **94.07%** (5.93 behind), per-image
  93.28%. Full table in `docs/report-62b5248.md`.
- Deliverables refreshed from CI 51297132869 (green
  linux+windows): `~/workspace/koko-rune-windows-single.zip`
  (52,643,017 bytes, sha256
  `2d528a230da2a824eb5b636762ab9c7bfbc57a76089723f20738da588455055d`,
  only `koko-rune.exe`, kokod embedded, double-click) and
  `~/workspace/koko-rune-windows-installer.zip` (57,594,334
  bytes, sha256
  `ff3a1b137f42697232bcb21119b1f4489c6ba3ddae7d3830d27d466a293eb03c`,
  only `koko-rune-setup.exe`, per-user, no admin).
- Screenshots refreshed: `parity/*.png` from the same CI
  run (69 snaps, 60 tracked changed).
- Honest catches, one line each: unsigned (SmartScreen may
  warn); Grope's Windows device test still zero, so not
  release-ready; worst surfaces dock (90.90), projects
  (92.22), terminal/find/picker/palette (~92.3–92.7).
- Next: parity iteration on dock history/editor, then the
  owed list in `docs/report-62b5248.md`; re-chase the pin
  only when koko main moves with code.
