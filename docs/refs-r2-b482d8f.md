# v1 R2 reference captures at `b482d8f`

Transcript, composer draft, and model picker reference snaps
for R2, captured 2026-12-22 from v1 `efrizalde/koko`
`b482d8f493096d9081b78b3f6c6bad2edab4e5f8` (v0.3.2) via CI run
51052836134, visually inspected clean (seeded state exact, no
intro dialog/toast/hover, Solid light+dark, 1280×820):

- `parity/transcript/reference-b482d8f/rich-bottom-{light,dark}-1280x820.png`
- `parity/composer/reference-b482d8f/draft-{light,dark}-1280x820.png`
- `parity/composer/reference-b482d8f/model-picker-{light,dark}-1280x820.png`

Each directory carries `manifest.json` (rev, seed, file sizes).
The pre-`b482d8f` PNGs in `koko-v2/parity/` stay informational;
gate R2 against these (transcript ≥91.9, composer ≥95.3,
picker ≥91.0, the Exact numbers).

## Scenes (Exact-era seed, re-shot at b482d8f)

Same seeded states the Exact gates were measured against, so
the numbers stay comparable; only the renderer era changed
(new sidebar cards, compact composer, `Type / for commands`,
`Ask` permission chip, picker with Add Provider + effort
slider):

- **Transcript tail** — fakedaemon `full` profile (Alpha in
  transcript-era order), "Transcript parity fixture"
  (`tid(13)`) selected, tail framed: last four turns visible,
  footer times 9:13–9:16 AM (`TZ=UTC` pinned; seed stamps are
  `2026-12-09T09:1xZ`), inline-code chip in the last answer,
  thread composer below (Claude Code, no model pick).
- **Composer draft** — fakedaemon `composer` profile
  (Streaming second), New chat → Free chat picked in the
  headline picker (new-chat scope otherwise resolves to
  Alpha), stored client choices seeded as
  `koko.composer.choices` in `<data>/gpuix-ui.json`: Codex /
  GPT-6.1-Sol / Low, the state the draft/picker references
  were captured with. Fresh-install defaults (Claude Code, no
  model) are a different scene.
- **Model picker** — same draft, picker opened from the model
  chip: Codex tab selected, 8 agents, Agent default + 6 Codex
  models with Ctrl-1…6, Low effort slider, Add Provider.

## Harness

- `tools/refs/capture-v1-r2.sh [out-root]` — sidebar harness
  pattern (`capture-v1-sidebar.sh`, docs/refs-b482d8f.md):
  v1 checkout at the pinned rev, `pnpm install
  --frozen-lockfile`, fork GPUIX addon build, seeded daemon,
  Xvfb capture, PNG IHDR + RPC verification, manifests. One
  fakedaemon per scene group (`full`, then `composer`), logs
  beside the parity layout in the out root.
- `tools/refs/capture-r2.ts` — automation driver, copied
  into the v1 tree by the shell script. Pins match the sidebar
  driver (appearance, opaque, Solid, reduced motion,
  1280×820, `This computer`, fresh scratch dirs) plus `TZ=UTC`.
  Probes are testids, not text (prose/inline-code text nodes
  split; `getByText` matched nothing on a correctly painted
  tail). The Machines intro is dismissed before scene probes —
  behind its scrim nothing matches. Pointer parked off-content
  (titlebar centre for transcript, below the composer for
  draft/picker) so no hover paint is filed.
- `xtask` `fakedaemon` (Rust; was `fakedaemon.py`) — two
  shapes added for these scenes: `threads.diff` (empty Diff, per-turn footer
  hydration) and `git.branches` (`main` only; the Alpha draft
  tray loads branches before Free chat is picked, and generic
  `{}` crashed the page).
- `.github/workflows/refs-r2.yml` — `ubuntu-22.04`, same
  packages/cache as `refs-b482d8f.yml`, uploads the parity
  layout + fakedaemon logs as `r2-refs-b482d8f`. PNGs are
  committed from the reviewed artifact, not straight from CI.
  Local capture stays blocked on this machine (no Vulkan ICD /
  `libxkbcommon-x11`, docs/refs-b482d8f.md); CI is the route.

## Visual judging bar

By eye at native 1280×820 before filing: full frame paints;
seeded sidebar exact per profile; transcript tail is the
fixture's last turns with 9:1x AM footers and no hover footer
overlap; draft reads Free chat with `GPT-6.1-Sol Low` chip and
no tray/pick-up; picker shows Codex selected with all 6 models
and the Low slider unclipped; no intro/toast/menu leftovers.
Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`; a high Δ8/255 % with visibly
wrong layout/type/icons is not a pass.
