# Onboarding redesign port (v1 04b022b)

Base `feat/refs-04b022b` (94e33f5), v1 pin
`04b022b1c907021d032c49e50e300ce0875c1948` (koko v0.4.5,
redesign PR #1721 via b135e4b).

## Ported

- Gargantua ASCII engine (`src/gargantua.rs`): ramp, tier
  thresholds, dynamic camera frame + fixed LUT frame, B-roll
  4-shot loop, banner breathing camera, morph camera, tether
  glyphs. Paint in `src/gargantua_paint.rs` (backdrop, fixed
  block, banner artwork).
- Hero (`src/onboarding.rs`): bone/obsidian void, twin-K mark,
  "Run coding agents in parallel.", Set up Koko + Enter cap,
  connect/skip ghosts, reduced-motion caption, scrim ellipse.
  Enter starts setup.
- Stepper + step footer: 52 bar, visited checkmarks, 70
  footer with back/summary/primary, Cmd/Ctrl+Enter primary.
- Agents Orbital Capture (`src/orbital.rs`): inner/outer
  rings, default crown, capsules, tethers, anchored detail
  card, tools strip, Escape/D keys.
- Projects & workflow split, style split with live preview,
  connect panels (`src/onboarding_style.rs`).
- Settings About "Setup Again" row (`about-setup-again`)
  restarting the flow at hero with data intact.
- Seeded scenes: onboarding, onboarding-dark,
  onboarding-agents, onboarding-projects, onboarding-style,
  onboarding-connect (reduced-motion still, elapsed/phase 0).

## Parity (Δ8 vs parity/r5/reference-04b022b)

| surface | before | after |
| --- | --- | --- |
| onboarding light | 0.94 | 87.57 |
| onboarding dark | 87.17 | 87.23 |
| onboarding surface | 44.0547 | 87.40 |

Eye-checked side-by-side: lockup, CTA, caption and ASCII
field land on the reference; remaining delta is mono glyph
raster (Geist Mono vs v1 mono) and ASCII cell phase.
Derived 18-surface mean if other surfaces unchanged:
92.8177 + (87.40 - 44.0547)/18 = 95.2258 (not re-measured).

## Gates

- `cargo fmt --check` clean
- `cargo clippy --workspace --all-targets -- -D warnings` clean
- `cargo test --workspace`: 295 + 11 passed, 0 failed
- ohmyrust audit: errors 2, warnings 56, findings 58 —
  identical to base, 0 new

## Owed / deviations (honest)

- Banner artwork (`banner_frame`/`banner_el`) ported, but
  rune has no UpdateSurface/WhatsNew or NetworkIntro host
  surface yet; nothing mounts it. Not faked onto machines.
- Agent detection states simplified: readiness from catalog
  availability (seeded all-ready); no sign-in/models/update/
  account rows or install actions in the detail card.
- No live QR/invite in connect (placeholder), no project
  scan/import engine (seeded rows + intents), no editor
  select, MCP count fixed 0.
- Hero↔agents morph camera ported and tested but the live
  transition still cuts; OS reduced-motion not queried
  (seeded still, live animates). Geometry fixed at the
  1280x820 reference window.
- Settings search entry for setup-again not added: rune's
  search index is theme-studio only and lands on Appearance.
