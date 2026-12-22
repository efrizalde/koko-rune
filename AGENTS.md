# House rules

- Base: koko v1 (`efrizalde/koko` v0.3.2) behaviour/UI 1:1 on Rune.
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
- Parity honesty: seeded `--snap` scenes vs v0.3.2 refs, Δ8/255,
  per surface, never inflated. No release-ready claim without
  verified Windows exe + device test.
- Windows deliverable: double-click single exe, no terminal/env;
  unsigned installer, SmartScreen stated; kokod required for data.
