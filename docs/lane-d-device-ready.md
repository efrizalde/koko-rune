# Lane D: dock/settings parity + device-ready (2026-12-23)

Base main `57bb93c`, refs `reference-8e4c057`, Δ8 exact
via `xtask compare`, snaps eye-checked.

## Dock: 90.27 -> 90.82 (14 frames)

Missing v1 Environment Commit subline ("1 staged only,
unstaged stays") compressed every Changes/History frame.
Now parsed from real `git.status` `staged_files` /
`unstaged_files` (absent on older daemon = no subline,
never faked) and painted under Commit.

| frame | before | after |
| --- | --- | --- |
| changes | 89.41 | 90.82 |
| changes-dark | 89.54 | 90.91 |
| history | 87.78 | 89.66 |
| history-dark | 86.59 | 89.65 |
| files / files-dark | 92.00 / 92.24 | unchanged |
| editor / editor-dark | 89.68 / 89.78 | unchanged |
| pulls / pulls-dark | 90.63 / 90.75 | unchanged |
| previews / previews-dark | 91.33 / 91.57 | unchanged |
| notes / notes-dark | 91.16 / 91.25 | unchanged |

Remaining editor/history gap by eye: coloured glyph icons
vs v1 monochrome (glyph lane), transcript file-row
truncation, ref tooltip capture artifact. Editor syntax
colours and lime tab underline already match.

## Settings dark lime sweep

Dark tracks light within 0.1 on general (93.65/93.56),
appearance (94.58/94.49), accounts (94.93/94.88); lime
on-toggle + chevrons paint as v1. Agents is the outlier
(89.79 light / 84.62 dark): seed shape (installed count,
switches, catalog grid) + segmented-selected lime, owned
by the settings-041 lane, not a lime-token problem.

## Device-ready: upgrade + installer smoke (Windows CI)

- kokod upgrade path: previous shipped kokod
  (`b482d8f`, v0.3.2) seeds a real KokoRune data dir,
  then the new build (bundled pin, since moved past `8e4c057`) opens the same dir
  via `--check-bundle`; asserts health, pin, daemon
  token preserved (device identity), no data file lost.
- Installer: silent install, reinstall-over itself (the
  newer-build device path), installed `--check-bundle`,
  silent uninstall removes both exes.
- Still honest: unsigned (SmartScreen may warn), no
  Grope device test yet, bundled pin moves with v1 while
  v1 main has moved past 12f9ba8 (refs/pin lanes).
