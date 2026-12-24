# Handoff to Opus — koko-rune, 2026-12-24 (round-12 final)

You are taking over `efrizalde/koko-rune`: koko v1
(`efrizalde/koko`) behaviour/UI ported 1:1 to Rune
(anomalyco/rune, Rust). Grope's rules, settled:
latest koko main is base and judge (chase it, never
a stale pin, name the measured pin with every
number); never ask his go, just deliver the 1:1 app;
judge by eye against v1, not only %; double-click
Windows exe/installer, no terminal/env; conventional
commits with scope + `Milestone:` footer, no AI
attribution; push as work lands; no release-ready
claim without Grope's Windows device test (still
zero) — and mobile later needs a signed APK.
Skills in force: rust-anything (most important:
record v1 first, port piece by piece, diff/gate
proof), ohmyrust (audit 0 errors + fmt + clippy
`-D warnings` + test), ponytail, antislop.
House rules: `AGENTS.md`. Unit state: `docs/port-map.md`.

## Exact state at handoff

- Pin: koko main is still exactly
  `49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3,
  2026-12-23T17:09:43Z), verified 2026-12-24 via
  `git ls-remote` + GitHub API. Not past it. Refs
  (`parity/*/reference-49fe014/`), bundled kokod ref
  in `.github/workflows/ci.yml`, and the capture
  harness (`tools/refs/`, the only JS/TS in the repo,
  never shipped) all stay at 49fe014. The moment
  koko main moves past it with code: bump all three
  together, re-capture refs, port the delta, and
  only then quote a mean — always with its pin.
- Measured build: merged main `0a4badf`, CI
  51505406695 linux + windows green. Exact Δ8
  whole-frame 1280x820, 48 seeded frames vs
  reference-49fe014 (`cargo run -p xtask -- compare
  REF NEW`, per-frame 2dp): **18-surface mean
  95.9492% (4.0508 behind)**, per-image 95.4646%
  (4.5354 behind). Full per-surface table:
  `docs/report-49fe014.md` (round-12 final, top).
  Worst: dock 94.01 (editor tab 93.12/92.79,
  history 93.66/93.36), terminal 94.64, find 94.70,
  projects 94.78, transcript 95.10. Best: composer
  97.44, sidebar 97.41. Residual is mostly text
  AA/LCD fringe + brand glyphs vs v1; literal
  100.00% pixels is not reachable — do not promise
  it, do not inflate, do not remove features to
  pass a check.
- Screenshots: `parity/*.png` are the `0a4badf` CI
  snaps (69-PNG artifact, 62 tracked names
  byte-identical, 56 changed). Eye-checked
  sidebar-selected light, picker-open light,
  dock-editor dark: v1-like, no clipping/breakage.
- Windows deliverables, from `0a4badf`'s
  `koko-windows` artifact (CI 51505406695),
  byte-identical to artifact, single-entry,
  `unzip -t` clean:
  - `~/workspace/koko-rune-windows-single.zip`
    53,806,074 B, sha256
    `9106c1096a8afbdae3047c19e575c492d6a7afb929b9b55eaad5c4edddd14d25`
    — exactly `koko-rune.exe` (136,489,984 B).
    Double-click: auto-starts bundled kokod
    (49fe014, embedded), own `%LOCALAPPDATA%\KokoRune`
    data/port/token, kills it on exit; v1 `~/.koko`
    and port 4173 never touched. `KOKO_URL` +
    `KOKO_TOKEN` only for a remote daemon override.
    See `docs/bundled-kokod.md`.
  - `~/workspace/koko-rune-windows-installer.zip`
    58,495,437 B, sha256
    `573aae72c8daa598cff58f4222a193fd709c65758d6b0384cbab25953d787050`
    — exactly `koko-rune-setup.exe` (59,030,038 B),
    per-user Inno Setup, no admin, silent
    install/uninstall CI-tested.
  - Unsigned: SmartScreen may warn (More info → Run
    anyway). Signing is Grope's cert decision.
    Device test zero: not release-ready.

## In flight (not in 0a4badf, not in the zips)

Round-12 lanes, CI in progress at write time:
`feat/dock-hist-editor-r12`,
`feat/term-find-proj-r12`, `feat/parity-sweep12`.
Merge them (worktree per lane, merge to main, push),
then re-measure the new main from its green CI
snaps, refresh both zips from its `koko-windows`
artifact, and update `docs/report-49fe014.md` +
`docs/port-map.md` + this file with the new exact
mean and pin. Do not quote 95.9492 for any build
other than `0a4badf`.

## How to work it

- Parity loop: seeded `--snap` scenes vs
  `parity/*/reference-49fe014/`; iterate worst-first
  (dock editor/history, terminal, find, projects,
  transcript). Look at the snap image before
  claiming; if it looks off, it is off.
- Gate per slice: ohmyrust audit 0/0, `cargo fmt`,
  clippy `-D warnings`, `cargo test --workspace`,
  CI green linux + windows. CI also gates: no
  JS/TS outside `tools/refs/`, no Python anywhere,
  shipped zips contain exactly the exe/installer,
  bundled-daemon smoke (`--check-bundle`, own
  dir/port, upgrade from v0.3.2 kokod data).
- Windows job takes ~50 min; linux ~3 min. Snaps
  come from the linux job's `snaps` artifact; zips
  from the windows job's `koko-windows` artifact
  (`gh run download <id> -n snaps|koko-windows`).
- App + `xtask/` are Rust only. Rust 1.100.1 pin.
  Framework pin: `docs/framework-pin.md`.
  Roadmap: `docs/rune-port.md`.

## Owed (from port-map / lane docs, worst first)

1. Round-12 merges + re-measure + zip refresh (above).
2. Pin chase past 49fe014 when koko main moves.
3. Parity: dock editor/history text AA, terminal,
   find, projects, transcript.
4. Features: multi-machine account queue/borrow/
   handoff, embedded login terminal, legacy sign-in,
   paste-from, account-menu keyboard nav,
   message/file quote chips + quote persistence,
   terminal blink/overline paint
   (`docs/owed-account-marks-r11.md`); plus owed
   items in `docs/owed-staging-r11.md`,
   `docs/owed-term-signin-r10.md`,
   `docs/owed-agent-toasts.md`,
   `docs/owed-md-outline.md`, `docs/owed-spaces-filter.md`.
5. Grope's Windows device test (biggest unknown),
   code signing, then signed APK/mobile (daemon is
   kept ready to receive mobile; desktop first).

## Reporting to Grope

Silence until it counts: a usable build, a milestone
he is waiting on, a hard block only he can clear, or
exact numbers when he asks (percent achieved, how
much behind, measured pin explicit — full markdown
report when asked). No routine CI/commit/small-gain
stream. Short, plain, honest; name blockers and
route around them.
