# Report: r53 measure+deliver vs koko `7d6028d` — 2026-12-27

Lane `feat/measure-r53` off origin/main `4ac3d56`
(r52 merged report; merged code head `30fb2c9`).
koko main re-verified at lane start:
`7d6028db3a54f758dffb2b936c56197fc121367b` (v0.5.1)
= pin (`src/bundle.rs` `KOKOD_PIN`) = refs =
bundled kokod.

**Stale-pin label (lane end):** koko main moved
during the lane (runtime restart while waiting on
windows CI) to
`a29d4c69c679027fd5a746fcc98b6c1097970745`
(v0.5.2, 2026-12-27) — 360 commits ahead of
`7d6028d`, 0 behind (compare API; file list caps
at 300, commit list at 250). Every number and
zip below is measured/built against `7d6028d`
and is **stale vs latest `a29d4c6`**; none is an
`a29d4c6` number. Delta audit (subjects, capped
250): mostly desktop accessibility speech
(dialog/card/action results), perf (transcript/
find/scroll/terminal), plus named features —
repo clone into project (protocol+desktop+mobile),
Storage worktrees list/free, sidebar group by
worktree, skill insert-as-text, image-preview
region attach, attachment budget, schedule
steer-or-start + grace cleanup, attention recap,
usage by-day, startup recovery screen, onboarding
default sidebar view, Git actions row hidden,
GitLab/Bitbucket pull rename, settings skeletons,
1h cache-write/fast pricing. Chase owed whole:
pin + bundled kokod bump to latest, refs
recapture at the new pin, delta port lanes for
the features above — not done in this lane, no
pin bump shipped without its refs/port (that
would dress a stale build as latest).

## Exact re-measure vs 7d6028d refs

Seeded snaps from merged-main CI 52111425417
(`merge/r52` at merged code head `30fb2c9`) linux
`snaps` artifact (125 scenes; linux success — fmt
+ clippy `-D warnings` + test + gates). Refs: 48
PNGs `parity/*/reference-7d6028d/` (sparse-excluded,
extracted via `git archive` to scratch). Δ8/255
whole-frame 1280x820, 48 frames, per-frame 2dp,
18 surfaces, `xtask compare` per frame — same
method as r48–r52.

- **18-surface mean 96.4069% — 3.5931 behind**
- **per-image mean 96.0898% — 3.9102 behind**
- worst surface dock 95.1386, find 95.5400
  (95.71/95.37), projects 95.6700 (95.84/95.50),
  transcript 95.7250 (95.89/95.56), terminal
  95.7500 (95.96/95.54), settings-general
  95.8150 (95.94/95.69), settings-appearance
  96.1250 (96.19/96.06), picker 96.2750
  (96.42/96.13), palette 96.3300 (96.47/96.19),
  requests 96.5900 (96.72/96.46), machines
  96.5950 (96.71/96.48), onboarding 96.5950
  (96.96/96.23), schedules 96.6750
  (96.85/96.50), settings-agents 96.8050
  (96.99/96.62), settings-accounts 96.9650
  (97.05/96.88), tasks 96.9850 (97.07/96.90),
  sidebar 97.7300 (97.83/97.63), composer
  98.0150 (98.12/97.91).
- dock tabs light/dark: changes 95.34/94.95,
  history 95.14/94.66, files 95.94/95.55,
  editor 95.06/94.28 (worst frame
  dock-editor-dark), pulls 95.32/94.92,
  previews 95.64/95.21, notes 95.19/94.74.
  Best frame composer-draft 98.12.

Delta vs r52 measure at `30853b7` (96.4069 /
96.0898, same refs): **+0.0000 / +0.0000** —
every one of the 48 frames scores identically
post-r52-merge. r52 lanes were behaviour work;
seeded paint unchanged, residual is the text-AA
floor (`docs/text-aa.md`). Eye-checked
dock-editor-dark snap vs its 7d6028d ref:
layout, gutter, tabs, chips and content land on
the reference; residual is glyph weight/AA.
No frames missing, nothing projected. Literal
100 unreachable under current Rune AA.

## Windows zips

Refreshed from CI 52111425417 on merged code
head `30fb2c9` — first green windows run at/after
`30fb2c9` (linux + windows success; windows incl.
bundled-kokod build from pin `7d6028d`,
`check-bundle ok` with
`kokod_pin=7d6028db3a54f758dffb2b936c56197fc121367b`
in the job log, daemon smoke, kokod upgrade
path, silent install/uninstall, no-JS/TS/Python
gate). Main-head CI 52112990956 at `4ac3d56`
(docs-only on top) also completed success.
`koko-windows` artifact installed on disk:

- `~/workspace/koko-rune-windows-single.zip`
  sha256 `b361e398c9e74b760bb3238a277c6c3860eca
  0c527b9d9fb3d1b44ae34a5aa06`, 60,870,270 B,
  single entry `koko-rune.exe` (155,497,984 B).
- `~/workspace/koko-rune-windows-installer.zip`
  sha256 `3cf1039dd8a23c2a88ce01c2cc886e2b46442
  62f8c8ebf9fdf6525b4436a2e77`, 65,382,808 B,
  single entry `koko-rune-setup.exe`
  (65,916,074 B).

Bundled kokod `7d6028d` (stale vs latest koko
`a29d4c6`, see label above), unsigned
(SmartScreen expected). This clears the zip
refresh owed from the r52 merged head. koko main
re-verified at lane end: `a29d4c6`, chase owed
as above.

Not release-ready: unsigned, no device test.
