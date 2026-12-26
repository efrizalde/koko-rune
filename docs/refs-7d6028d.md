# v1 reference captures at `7d6028d` (v0.5.1)

Pin chase `9f61367` ->
`7d6028db3a54f758dffb2b936c56197fc121367b` (koko main,
merge PR #2058, 12 commits past `9f61367`, re-verified
latest main at lane start 2026-12-27). The 12 commits:
perf (Blood PNG avatar decode, transcript pane/search,
file-search keys) + Muse provider restore for 0.5.1 +
release-notes accounting. Muse restore touches
settings accounts/agents, onboarding, provider marks and
model naming, so frames may move; perf commits should
not. Delta audit: `docs/v1-7d6028d-delta.md`. The pin
lane retargeted the bundled kokod pin (`src/bundle.rs`
`KOKOD_PIN`, `.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`, v1 `PROTOCOL_VERSION` still 1)
and this lane the five refs workflows + `tools/refs/`
harness (cache key `refs-addon-7d6028d-v1`, artifact
names `*-refs-7d6028d`, `reference-7d6028d/` dirs,
`.gitignore` whitelist; merged trigger branch `main`).
Seed version strings and `APP_VERSION` stay 0.5.1.
Parity vs `9f61367`
refs (r44 merged 96.3242 / 96.0135) is stale-pin from
this lane on; nothing is a 7d6028d number until captures
below complete and are re-measured.

## r45: all 48 frames filed + first exact measure vs 7d6028d

All five refs workflows success on feat/refs-r45
`a9217b8`, 2026-12-27 — refs-sidebar 52009970801,
refs-r2 52009970819, refs-dock 52009970877, refs-r4
52009970860, refs-r5 52009970858. Filed all 48 frames
(24 light + 24 dark: sidebar 2, transcript 2, composer
4, dock 14, r4 12, r5 14) + 6 manifests + READMEs under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-7d6028d/`
from those reviewed artifacts. Manifests all carry
`v1_rev 7d6028db3a54f758dffb2b936c56197fc121367b`.
Koko main re-verified still `7d6028d` at filing.

Hash/pixel proof vs `reference-9f61367/`: 27 frames
byte-identical (sha256); 18 more differ by 1-4 pixels
at max channel delta 1 (capture AA noise, zero pixels
past Δ8); dock notes both themes differ only in the
age label ticking `2w` -> `3w` (96/94 px past Δ8,
x1238-1245 — seed dates ageing, not code); palette-dark
is the one real row change (7419 px past Δ8): the
9f61367 dark capture carried a `Switch to recent
thread` row the light capture never had, the 7d6028d
dark capture matches the light row set (`Resume
session` first, `Copy link or path of this surface`
visible at the foot) — eye-checked both crops, no
palette code changed in the 12 commits, so the old
dark frame was the state variant. Muse provider
restore is snap-invisible in the seeded scenes
(settings-accounts/agents, onboarding, model-picker
frames byte-identical or 1px noise). No partial or
wrong-surface frames.

First exact measure vs 7d6028d refs, Δ8 whole-frame
1280x820, 48 frames, per-frame 2dp, seeded snaps from
main CI 52008997251 linux `snaps` artifact at
`b744974` (r44 merged head; this lane changes no app
code). Method cross-checked first: re-running it over
the same snaps vs `reference-9f61367/` reproduces the
r44 merged numbers 96.3242 / 96.0135 exactly, every
surface.

- **18-surface mean 96.3295% — 3.6705 behind**
- **per-image mean 96.0175% — 3.9825 behind**
- worst surface dock 95.0814, terminal 95.3300
  (95.48/95.18), find 95.5000 (95.65/95.35), projects
  95.6200 (95.76/95.48), transcript 95.6750
  (95.81/95.54), settings-general 95.8300
  (95.96/95.70), onboarding 96.0100 (96.50/95.52),
  settings-appearance 96.1400 (96.21/96.07), picker
  96.2200 (96.33/96.11), palette 96.3200
  (96.46/96.18), requests 96.5400 (96.66/96.42),
  machines 96.6100 (96.73/96.49), schedules 96.6650
  (96.83/96.50), settings-agents 96.8150
  (97.01/96.62), tasks 96.9650 (97.07/96.86),
  settings-accounts 96.9800 (97.07/96.89), sidebar
  97.6850 (97.77/97.60), composer 97.9450
  (98.02/97.87).

Delta vs r44 merged vs 9f61367 refs (96.3242 /
96.0135): **+0.0053 mean, +0.0040 per-image**, entirely
palette-dark 95.99 -> 96.18 from the row-set change
above; every other frame score-identical at 2dp
(notes age tick included). No Rune change, no
regression or improvement claim beyond the ref frame
itself. Pin-labelled 7d6028d, latest main at filing.
Not release-ready: unsigned, no device test.
