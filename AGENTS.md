# House rules

- Base: koko v1 (`efrizalde/koko` v0.4.4) behaviour/UI 1:1 on Rune.
  v1 wins any conflict with v2 code. Roadmap: `docs/rune-port.md`.
- Skills in force (Grope): ohmyrust, ponytail, antislop.
  - ohmyrust: audit before/after slices, 0 errors target, gate =
    audit + fmt + clippy `-D warnings` + test. BeautifulRust lints
    in `Cargo.toml`/`clippy.toml` are load-bearing, don't relax.
  - ponytail: smallest complete change, no speculative abstraction,
    deletion beats addition, one small test per non-trivial logic.
  - antislop: UI/copy crafted from v1 tokens, no generic AI look.
- Conventional commits with scope + `Milestone:` footer.
  No AI attribution. Push as work lands.
- Parity honesty: seeded `--snap` scenes vs v0.4.4 refs, Δ8/255,
  per surface, never inflated. No release-ready claim without
  verified Windows exe + device test.
- Windows deliverable: double-click single exe, no terminal/env;
  unsigned installer, SmartScreen stated; kokod bundled
  (embedded sidecar, own KokoRune data dir/port/token,
  auto-started; docs/bundled-kokod.md), remote
  `KOKO_URL`+`KOKO_TOKEN` override only. Never v1's
  `~/.koko`/4173.
- rust-anything (most important, Grope): v1 original is judge.
  Record behaviour first, port piece by piece, diff/gate proof
  before any unit is done. For UI units the recording is the
  seeded v0.4.4 reference snap + scripted input; gate = parity %
  at/above the Exact number + ohmyrust gate green. Logic units
  (protocol/client/core) use rust-anything record/diff/gate
  against v1 where applicable. Unit state lives in
  `docs/port-map.md`; claim a unit before starting it.
- Visual bar (Grope, 2026-12-22): Exact UI judged unusable,
  kindergarten-made. Rune must actually look like v1. No
  placeholder/kindergarten UI shipped as progress. Parity snaps
  judged visually side-by-side vs v1 refs, not just %; if it
  looks off, it is off. Look at the snap image before claiming.
- Language boundary: app (`src/`) and parity tooling
  (`xtask/`, dev-only) are Rust; no Python anywhere. The
  only JS/TS in the repo is `tools/refs/` — the v1 capture
  harness that drives v1's gpuix automation API to record
  reference snaps; never app code, never shipped (CI gates
  JS/TS outside `tools/refs/` and script files in the
  Windows zips). Parity: `cargo run -p xtask -- compare|
  side-by-side|fakedaemon|manifest-*`.
