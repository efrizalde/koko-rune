# Report: r44 merged vs koko `9f61367` — 2026-12-27

All 12 settled r44 lanes merged into main off
`b5e628e` (origin/main re-checked before push,
unmoved): refs `021b07d`, palscol `9d34d32`,
palsend `b195bd6`, palav `544478e`, wtmerge
`8361b09`, palhb `c0414ae`, rtl `045f4be`, keys
`7b0e42b`, spoken `6ebb15f`, notes `3f960a0`,
proto `0873be6`, deliver `ae9f6c0`. Merged head
`b744974`
(`b7449749d86c5921e89379f551931f1c2443918a`),
pushed to main; this report lands on top.

Pin label: parity, refs and bundled kokod are
`9f61367` (v0.5.1). Koko main has since moved —
`0980a66` (+5) at round start, re-verified
`7d6028d` (+12 past the pin) at merge time — so
every number below is stale vs latest main until
the next chase. Not dressed as latest.

Conflicts, resolved keeping both lanes:

- proto/palsend, `src/features.rs` + `src/main.rs`:
  both lanes ported `palQueueNote`/`can_steer`.
  Kept proto's `PAL_QUEUE_JOIN_FEATURE` +
  `supports_pal_join` + `CONFIRMS_LATER` and
  palsend's provider-kind/version lookup in the
  queued tray, its always-send placeholder and
  no-model-gate removal; `can_send` keeps proto's
  `current_problem` refusal and drops the model
  gate; both test sets kept. One merge-introduced
  typo (`is_ascii_digit` uncalled in the version
  trim) failed the first CI clippy and was fixed
  in `b744974`.
- proto/palhb, `src/pals_rpc.rs`: one
  `PALS_TRANSFER_HEARTBEAT_V1` const, proto's
  `transfer_heartbeat_supported` plus palhb's
  heartbeat consent/budget/preset consts.
- palav/wtmerge, `docs/port-map.md`: all Round44
  rows kept.
- notes vs proto/keys vs proto+notes,
  `src/daemon.rs`/`src/main.rs`/`src/pals_ui.rs`:
  additive `ThreadRow`/`Thread` fields unioned
  (`problem`/`archived`, `comparison_group_id`/
  `created_at`/`inbound`, `compare_label`,
  `parent_thread_id`/`subagent`) in the structs,
  the list fold and every literal.
- palscol/palav sidebar and keys/spoken rest
  auto-merged clean, no textual conflict.

Gate: local `cargo fmt --check` clean, ohmyrust
audit 0 errors (96 warnings, normalized 96/100);
local clippy/test not run (machine
memory-starved, <1GiB available) — CI is the
gate, stated plainly. CI 52008997251 on
`b744974`: linux success (fmt + clippy
`-D warnings` + test + snaps 107 scenes,
21:09:19–21:13:36Z); windows still in progress
at report time.

## Exact re-measure vs 9f61367 refs

Seeded snaps from CI 52008997251 linux `snaps`
artifact at `b744974`. Δ8/255 whole-frame
1280x820, 48 frames, per-frame 2dp, 18
surfaces — same method as the refs lane, first
re-run over the `b5e628e` snaps reproducing its
96.3255 / 96.0152 exactly.

- **18-surface mean 96.3242% — 3.6758 behind**
- **per-image mean 96.0135% — 3.9865 behind**
- worst surface dock 95.0814, terminal 95.3300
  (95.48/95.18), find 95.5000 (95.65/95.35),
  projects 95.6200 (95.76/95.48), transcript
  95.6750 (95.81/95.54), settings-general 95.8300
  (95.96/95.70), onboarding 96.0100 (96.50/95.52),
  settings-appearance 96.1400 (96.21/96.07),
  picker 96.2200 (96.33/96.11), palette 96.2250
  (96.46/95.99), requests 96.5400 (96.66/96.42),
  machines 96.6100 (96.73/96.49), schedules
  96.6650 (96.83/96.50), settings-agents 96.8150
  (97.01/96.62), tasks 96.9650 (97.07/96.86),
  settings-accounts 96.9800 (97.07/96.89),
  sidebar 97.6850 (97.77/97.60), composer 97.9450
  (98.02/97.87).
- dock tabs light/dark: changes 95.24/94.85,
  history 95.09/94.60, files 95.90/95.54,
  editor 95.05/94.31 (worst frame
  dock-editor-dark), pulls 95.25/94.90, previews
  95.57/95.17, notes 95.04/94.63.

Delta vs the refs lane's `b5e628e` measure vs
the same 9f61367 refs (96.3255 / 96.0152):
**-0.0013 mean, -0.0017 per-image**. The whole
move is one 22px sidebar patch (the palscol
collapsible-section chevron at x99–106, y177–181)
crossing the 2dp rounding line on 8 frames
(composer-draft-dark, dock changes both themes,
dock files/notes dark, requests both themes,
terminal dark, each -0.01); every other frame
score-identical. Eye-checked dock-editor-dark:
geometry/content on ref, residual is text
AA/glyph weight, collapsible Pals/Projects/
Recents chevrons present. No frames missing,
nothing projected or rounded up. Most r44 lanes
were behaviour (queue-join notes, heartbeat,
worktree merge dialog, rebindable keys, spoken
results, RTL, comparison labels) with no
seeded-frame change.

## Windows zips

Refresh owed: the merged-head windows job
(CI 52008997251, started 21:09:16Z) had not
finished at report time, so the zips on disk
are still the deliver lane's green `b5e628e`
build (bundled kokod `9f61367`, unsigned):

- `~/workspace/koko-rune-windows-single.zip`
  59,069,571 B, sha256 `d78b4d4f…`
- `~/workspace/koko-rune-windows-installer.zip`
  64,035,438 B, sha256 `11493209…`

Refresh from the `b744974` windows artifact
once that job is green; do not quote the
`b5e628e` zips as the r44 merged build.
Unsigned (SmartScreen may warn), no Grope
Windows device test — not release-ready.
