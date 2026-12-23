# koko-rune

Koko desktop rebuilt on [Rune](https://github.com/anomalyco/rune)
(MIT native Rust UI framework behind OpenCode 2.6), porting
[koko v1](https://github.com/efrizalde/koko) v0.4.3 behaviour/UI 1:1.
`kokod` stays the data backend, bundled inside the app:
Koko Rune is a different app from v1, with its own data dir
(`%LOCALAPPDATA%\KokoRune`), port, and token.

Roadmap and parity gates: [docs/rune-port.md](docs/rune-port.md).
Framework pin: [docs/framework-pin.md](docs/framework-pin.md).

Status: R1 shell+sidebar + daemon client; R2 transcript +
composer + model picker + daemon RPC (providers.list,
thread send, attachment upload); R3 dock + projects org
controls; R4 settings/requests/schedules first slice —
merged, parity-gated where v1 reference snaps exist
(docs/port-map.md). Dock/projects/settings data is still
seeded locally; daemon wiring for those surfaces is owed.
Not release-ready; no device test yet. Windows build is
unsigned (SmartScreen may warn: More info → Run anyway).
Double-click `koko-rune.exe` and it auto-starts its bundled
`kokod` — no external daemon or env needed; set
`KOKO_URL` + `KOKO_TOKEN` only to use a remote daemon
instead (docs/bundled-kokod.md).

The app and all parity tooling (`xtask/`) are Rust. The
only JS/TS in the repo is `tools/refs/`, the isolated
harness that drives v1 (a TypeScript/gpuix app) to record
reference snaps — never shipped; see `tools/refs/README.md`.
