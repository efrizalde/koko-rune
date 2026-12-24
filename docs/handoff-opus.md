# Handoff to Opus — koko-rune, 2026-12-24 (final)

Final deadline measure: `docs/report-final-2026-12-24.md`.
Current koko main `5c889523ed4f3dfa008d4b44fd1492c7cb88a2c1`
(0.4.4). Refs/kokod/harness at `4f45f35`; the
4f45f35->5c88952 delta is mobile-find + 0.4.4
version/release-history only (audited in the final
report), pin bump to 5c88952 owed first. Exact
mean vs 4f45f35 refs (48 frames, build `272928f`):
**18-surface 95.9803% (4.0197 behind), per-image
95.5127% (4.4873 behind)**. Worst dock 94.11
(editor 93.20/92.85), terminal 94.69, find 94.75.
Windows zips: see final report (272928f artifact
refresh; round-13 9a5be28 zips until it lands).
Unsigned, device test zero, not release-ready.
The round-13 state below is superseded where it
conflicts with this section.

---

# Handoff to Opus — koko-rune, 2026-12-24 (round 13)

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

- Pin: koko main MOVED past 49fe014 during round
  13. Latest is now
  `d80a6a22e8060f4bd1df13ad270eecd82406d10b`
  (merge PR #1705, 2026-12-24T05:52:14Z), 72
  commits / 229 files ahead of
  `49fe0143281d34c0b9e910aac54c499b6442cd5e`
  (0.4.3), verified 2026-12-24 via `git ls-remote`
  + GitHub API at run end (it was still 49fe014 at
  run start). Refs (`parity/*/reference-49fe014/`),
  bundled kokod ref in `.github/workflows/ci.yml`,
  and the capture harness (`tools/refs/`, the only
  JS/TS in the repo, never shipped) are all still
  at 49fe014 — bump all three together to d80a6a2,
  audit + port the delta, re-capture refs, and only
  then quote a mean as vs-latest. Until then every
  number below is vs the 49fe014 refs, labelled as
  such, never as latest main.
- Measured build: merged main `9a5be28` (round-12
  dock/terminal-find-projects/sweep merges), CI
  51514117342 linux + windows green. Exact Δ8
  whole-frame 1280x820, 48 seeded frames vs
  reference-49fe014 (`cargo run -p xtask -- compare
  REF NEW`, per-frame 2dp): **18-surface mean
  95.9833% (4.0167 behind)**, per-image 95.5171%
  (4.4829 behind). Full per-surface table:
  `docs/report-49fe014.md` (round 13, top). Worst:
  dock 94.12 (editor tab 93.21/92.86, history
  93.80/93.49), terminal 94.69, find 94.76,
  projects 94.84, transcript 95.15. Best: composer
  97.46, sidebar 97.45. Residual is mostly text
  AA/LCD fringe + brand glyphs vs v1; literal
  100.00% pixels is not reachable — do not promise
  it, do not inflate, do not remove features to
  pass a check.
- Screenshots: `parity/*.png` are the `9a5be28` CI
  snaps (69-PNG artifact, 62 tracked names
  byte-identical, 60 changed). Eye-checked
  sidebar-selected light, picker-open light,
  dock-editor dark: v1-like, no clipping/breakage.
- Windows deliverables, from `9a394c9`'s
  `koko-windows` artifact (CI 51522429421, linux +
  windows green), byte-identical to artifact,
  single-entry, `unzip -t` clean:
  - `~/workspace/koko-rune-windows-single.zip`
    53,905,250 B, sha256
    `c386864522ad4449d7e9dde12e3265df8c1e067a9ca50a18fce54d836832a42a`
    — exactly `koko-rune.exe` (136,783,872 B).
    Double-click: auto-starts bundled kokod
    (49fe014, embedded), own `%LOCALAPPDATA%\KokoRune`
    data/port/token, kills it on exit; v1 `~/.koko`
    and port 4173 never touched. `KOKO_URL` +
    `KOKO_TOKEN` only for a remote daemon override.
    See `docs/bundled-kokod.md`.
  - `~/workspace/koko-rune-windows-installer.zip`
    58,554,632 B, sha256
    `80d9e8b505a1bf84afc67f91b590646c9714babd8fe80aae4d227d0d41389f6b`
    — exactly `koko-rune-setup.exe` (59,089,204 B),
    per-user Inno Setup, no admin, silent
    install/uninstall CI-tested.
  - Unsigned: SmartScreen may warn (More info → Run
    anyway). Signing is Grope's cert decision.
    Device test zero: not release-ready.

## In flight (not in 9a394c9, not in the zips)

The d80a6a2 pin chase (above): 72-commit delta
audit, refs re-capture, bundled kokod + harness
bump, delta port, re-measure. Do not quote 95.9833
for any build other than `9a5be28`, and never as
vs-latest — it is vs the 49fe014 refs.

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

1. Pin chase to d80a6a2 (above): delta audit,
   refs/kokod/harness bump, port, re-measure,
   zip refresh from that main's green CI.
2. Keep chasing koko main past d80a6a2 as it moves.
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
