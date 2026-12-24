# Report: r19 merge vs koko `04b022b` — 2026-12-24

Merged to main `1c5845b` (from `d7c3d4e`, no conflicts),
in order: `feat/refs-04b022b` `94e33f5` (pin/refs/bundled
kokod chased to latest koko main `04b022b`, v0.4.5, 48
reference frames filed), `feat/appearance-r19` `4ca3d26`
(settings-appearance geometry), `feat/dock-r19` `ae8cd19`
(editor/history/changes ink), `feat/terminal-r19`
`cbe23ad` (v1 cell metrics, underline styles, full width
table), plus `1c5845b` fixing two pre-existing ohmyrust
silent-drop errors (`drop(remove_file(...))`).
Latest koko main re-verified `04b022b1c907021d032c49e50e300ce0875c1948`
at merge time; every number below is vs the `04b022b`
refs, not a stale pin.

Gate, local: `cargo fmt --check` clean, `cargo clippy
--workspace --all-targets -- -D warnings` clean,
`cargo test --workspace` green (287 + 11), ohmyrust
audit 0 errors / 56 warnings, normalized score 96.
CI 51598490141 at `1c5845b`: linux + windows success.

## Exact measure vs 04b022b refs

Seeded snaps from CI 51598490141 linux `snaps` artifact
(69 scenes, `--scale 1`), Δ8 whole-frame 1280x820,
48 frames, per-frame 2dp, vs
`parity/*/reference-04b022b/` (cross-checked with
`xtask compare`: appearance-light 96.23, onboarding-light
0.94):

- **18-surface mean 93.3397% — 6.6603 behind**
- **per-image mean 93.7121% — 6.2879 behind**
- excluding onboarding, other 17 surfaces mean 96.2388%

Up from the refs-lane re-measure 92.8177 / 93.3167 vs
the same `04b022b` refs (pre-r19): settings-appearance
86.8760 -> 96.1600 (+9.2840, the expected ~+9.29 lift),
dock 94.8135 -> 94.8293, terminal 95.0181 -> 95.1100;
all other surfaces unchanged at 2dp. The remaining drag
is onboarding 44.0550 alone: v1's redesign (Gargantua
ASCII hero, "Run coding agents in parallel.", Set up
Koko / Enter pill, light void `#F1F0EA`) is unported —
parallel onboarding lane owed. Without it the mean
would sit at the 96.2388 above; do not quote that as
the headline.

| surface | mean | light | dark |
|---|---:|---:|---:|
| composer | 97.7800 | 97.86 | 97.70 |
| sidebar | 97.6650 | 97.76 | 97.57 |
| settings-agents | 97.2600 | 97.42 | 97.10 |
| settings-accounts | 97.0300 | 97.12 | 96.94 |
| tasks | 96.9650 | 97.07 | 96.86 |
| schedules | 96.6600 | 96.83 | 96.49 |
| machines | 96.6300 | 96.75 | 96.51 |
| requests | 96.3850 | 96.50 | 96.27 |
| settings-appearance | 96.1600 | 96.23 | 96.09 |
| palette | 96.1550 | 96.30 | 96.01 |
| settings-general | 95.7850 | 95.92 | 95.65 |
| picker | 95.5800 | 95.69 | 95.47 |
| transcript | 95.4850 | 95.63 | 95.34 |
| projects | 95.3350 | 95.49 | 95.18 |
| find | 95.2450 | 95.41 | 95.08 |
| terminal | 95.1100 | 95.27 | 94.95 |
| dock | 94.8293 | — | — |
| onboarding | 44.0550 | 0.94 | 87.17 |

Dock tabs (mean, light/dark): files 95.3850
(95.61/95.16), notes 95.3450 (95.54/95.15), changes
94.7200 (94.92/94.52), pulls 94.6900 (94.87/94.51),
previews 94.6350 (94.81/94.46), history 94.5600
(94.81/94.31), editor 94.4700 (94.87/94.07, worst
non-onboarding frame editor-dark 94.07).

Eye-checked settings-appearance light vs ref: v1-like —
All/Theme/Background/Interface/Workspace tabs, Light/
Dark/System cards, Window Solid/Translucent, Color
theme catalog with Koko Bone selected, Customize/Copy
code present. Eye-checked onboarding ref light: new
hero as described above; rune still paints the old
hero, hence 0.94 light. `parity/*.png` refreshed from
these snaps (25 tracked frames changed: dock x14,
terminal, transcript x3, find, palette, projects,
each light+dark where applicable).

## CI + windows deliverables

Merged-main CI 51598490141 at `1c5845b` linux +
windows success (bundled kokod `04b022b`, v0.4.5).
Windows zips refreshed from its `koko-windows`
artifact, sha256-verified against the artifact copies,
both `unzip -t` clean, single-entry, no JS/TS/Python:
`~/workspace/koko-rune-windows-single.zip`
54,144,372 B sha256
`b2dd47e3e4e69d4708656ee34e2b728be82ff92d868c5974ae5be0b175dfe07c`
(single `koko-rune.exe` 137,525,248 B, kokod embedded,
own KokoRune data/port/token, v1 `~/.koko` never read)
and `~/workspace/koko-rune-windows-installer.zip`
58,688,894 B sha256
`e969f8a005b598d63adefae534b89ade345271a826ac2a8fd6da1760c08de027`
(single `koko-rune-setup.exe` 59,223,438 B).

Note: while this CI ran, origin main advanced past
`1c5845b` with the parallel onboarding port
(`0c7d317`, Gargantua vs `04b022b`) and picker lane
(`f382aa4`). The measure and zips above are exactly
`1c5845b` (pre-onboarding); re-measure + zip refresh
at/after `f382aa4` is owed by that merger and will
move the onboarding drag.

Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
Literal 100.00% is not reachable (text AA/LCD
fringe + brand glyphs); do not promise it.

## Owed

- Onboarding redesign port landed on origin after
  this measure (`0c7d317`); re-measure vs
  `reference-04b022b` + zip refresh at/after `f382aa4`
  owed. At `1c5845b` levels it was worth ~+2.90 on
  the 18-surface mean (44.0550 -> ~96.5 would put the
  mean near 96.25).
- Grope's Windows device test; code signing decision.

## Finisher update: `49113cd` -> `df14b40` — 2026-12-24

Latest koko main re-verified unchanged:
`04b022b1c907021d032c49e50e300ce0875c1948` (v0.4.5);
no chase owed. Head moved during this lane:
`49113cd` (onboarding+picker merge) -> `14d1753`
(dock-r20) -> `df14b40` (onboarding-r21). Every
number below is vs the `reference-04b022b` refs,
Δ8 whole-frame 1280x820, 48 frames, unrounded
per-frame (the 2dp-rounded-frame method in
docs/report-r20.md / report-r21.md differs by
<=0.0004).

CI: `49113cd` run 51607278875 linux + windows
success; `14d1753` run 51609868541 linux + windows
success; `df14b40` run 51615793119 linux success,
windows in progress at report time.

Exact measure from CI linux `snaps` (69 scenes):

- `49113cd`: **18-surface mean 95.7509% — 4.2491
  behind; per-image 95.5203% — 4.4797 behind.**
  Onboarding 87.3970 (87.57/87.23) worst, dock
  94.8283, picker 95.6422 (95.75/95.54).
- `14d1753`: **95.7555% — 4.2445 behind;
  per-image 95.5441% — 4.4559 behind** (dock-r20:
  dock 94.8283 -> 94.9099).
- `df14b40` (head): **18-surface mean 96.2065% —
  3.7935 behind; per-image 95.8824% — 4.1176
  behind.** Onboarding-r21: onboarding 87.3970 ->
  95.5162 (95.92/95.11). Worst surface now dock
  94.9099, then terminal 95.1090, find 95.2422.
  Best composer 97.7815, sidebar 97.6648.
  Worst frame dock-editor-dark 94.07.

| surface | mean | light | dark |
|---|---:|---:|---:|
| composer | 97.7815 | 97.86 | 97.70 |
| sidebar | 97.6648 | 97.76 | 97.57 |
| settings-agents | 97.2612 | 97.42 | 97.10 |
| settings-accounts | 97.0316 | 97.12 | 96.94 |
| tasks | 96.9629 | 97.07 | 96.86 |
| schedules | 96.6590 | 96.83 | 96.49 |
| machines | 96.6301 | 96.75 | 96.51 |
| requests | 96.3878 | 96.50 | 96.27 |
| settings-appearance | 96.1613 | 96.23 | 96.09 |
| palette | 96.1544 | 96.30 | 96.01 |
| settings-general | 95.7820 | 95.92 | 95.65 |
| picker | 95.6422 | 95.75 | 95.54 |
| onboarding | 95.5162 | 95.92 | 95.11 |
| transcript | 95.4846 | 95.63 | 95.34 |
| projects | 95.3369 | 95.49 | 95.18 |
| find | 95.2422 | 95.41 | 95.08 |
| terminal | 95.1090 | 95.27 | 94.95 |
| dock | 94.9099 | — | — |

Dock tabs: files 95.3845 (95.61/95.16), notes
95.3473 (95.54/95.15), previews 94.9577
(95.17/94.74), changes 94.8570 (95.06/94.65),
pulls 94.7623 (94.94/94.59), history 94.5894
(94.83/94.34), editor 94.4709 (94.87/94.07).

Eye-checked `parity/onboarding.png` and
`parity/picker-open.png` at head vs refs: v1-like
(Gargantua ASCII hero, bone void, twin-K,
"Run coding agents in parallel.", Set up Koko /
Enter pill; picker provider rail + Codex model
list + effort globe). `parity/*.png` refreshed
from the `df14b40` CI snaps (onboarding
light+dark changed in this commit; dock tabs
already filed at `14d1753`).

Windows zips refreshed from newest green main CI
51609868541 at `14d1753` (linux + windows success,
bundled kokod `04b022b`), single-entry, `unzip -t`
clean, sha256-verified:

- `~/workspace/koko-rune-windows-single.zip`
  54,217,070 B sha256
  `a027c1a3adb9770ed9be2817fe9ba299acb201b1e9bf3a8d74dd9b5a4623b389`
  (single `koko-rune.exe` 137,797,120 B, kokod
  embedded, own KokoRune data/port/token, v1
  `~/.koko` never read)
- `~/workspace/koko-rune-windows-installer.zip`
  58,726,136 B sha256
  `d9b35361d260b9ff067491cdb6324400360a30c678dae45150e094f47205cc35`
  (single `koko-rune-setup.exe` 59,260,754 B)

These zips are `14d1753`: they include
onboarding/picker/dock-r20 but not yet the
onboarding-r21 paint fix in `df14b40`; refresh
from `df14b40` owed when CI 51615793119 windows
goes green. Unsigned (SmartScreen may warn),
Grope's Windows device test still zero — not
release-ready. Literal 100.00% not reachable
(text AA/LCD fringe); do not promise it.

## r22 merge: `50edf43` -> `8f42c37` — 2026-12-24

Latest koko main re-verified unchanged at merge and
at report time: `04b022b1c907021d032c49e50e300ce0875c1948`
(v0.4.5); no pin/refs/kokod chase owed. Merged all
four r22 lanes (off `a817d5a`) onto main `50edf43`
(scrollfix, landed after the lanes branched), no
conflicts — terminal + find both touch `src/rest.rs`
and auto-merged keeping both: `feat/dock-r22`
`139a04d`, `feat/terminal-r22` `e8cd9ef`,
`feat/find-r22` `1379f63`, `feat/sweep-r22`
`408eac1`. Head `8f42c37`.

Gate, local: `cargo fmt --check` clean, `cargo
clippy --workspace --all-targets -- -D warnings`
clean, `cargo test --workspace` green (296 + 11),
ohmyrust audit 0 errors / 56 warnings, normalized
score 96. CI 51637441746 at `8f42c37`: linux +
windows success (bundled kokod `04b022b`, daemon
smoke, upgrade smoke, silent install/uninstall).

Exact measure from CI 51637441746 linux `snaps`
(69 scenes), Δ8 whole-frame 1280x820, 48 frames,
unrounded per-frame, vs `parity/*/reference-04b022b/`:

- **18-surface mean 96.2393% — 3.7607 behind**
- **per-image mean 95.9157% — 4.0843 behind**

Up from `df14b40` 96.2065 / 95.8824 (same refs):
picker 95.6422 -> 96.0338 (provider marks), find
95.2422 -> 95.3179, terminal 95.1090 -> 95.1496,
dock 94.9099 -> 94.9448, onboarding 95.5162 ->
95.5525, transcript 95.4846 -> 95.4899, projects
95.3369 -> 95.3422; composer 97.7815 -> 97.7797
(scrollfix jitter), rest unchanged at 4dp. Worst
surface dock 94.9448, then terminal 95.1496, find
95.3179; worst frame dock-editor-dark 94.0640;
best composer 97.7797.

| surface | mean | light | dark |
|---|---:|---:|---:|
| composer | 97.7797 | 97.86 | 97.70 |
| sidebar | 97.6653 | 97.76 | 97.57 |
| settings-agents | 97.2612 | 97.42 | 97.10 |
| settings-accounts | 97.0316 | 97.12 | 96.94 |
| tasks | 96.9629 | 97.07 | 96.86 |
| schedules | 96.6590 | 96.83 | 96.49 |
| machines | 96.6301 | 96.75 | 96.51 |
| requests | 96.3883 | 96.50 | 96.27 |
| settings-appearance | 96.1613 | 96.23 | 96.09 |
| palette | 96.1543 | 96.30 | 96.01 |
| picker | 96.0338 | 96.15 | 95.92 |
| settings-general | 95.7820 | 95.92 | 95.65 |
| onboarding | 95.5525 | 95.96 | 95.14 |
| transcript | 95.4899 | 95.63 | 95.35 |
| projects | 95.3422 | 95.50 | 95.19 |
| find | 95.3179 | 95.48 | 95.16 |
| terminal | 95.1496 | 95.31 | 94.99 |
| dock | 94.9448 | — | — |

Dock tabs: files 95.4602 (95.64/95.28), notes
95.3453 (95.54/95.15), previews 95.0702
(95.28/94.86), changes 94.8589 (95.06/94.65),
pulls 94.7716 (94.95/94.59), history 94.6392
(94.89/94.39), editor 94.4685 (94.87/94.06).

Eye-checked `parity/picker-open.png` (real provider
marks in the rail — Claude asterisk, pi, Oh My Pi,
Cursor, Antigravity, Grok — Codex model list,
effort globe; v1-like) and `parity/dock-editor-dark.png`
(editor tab, syntax ink, transcript column; v1-like,
residual glyph AA). `parity/*.png` refreshed from
the `8f42c37` CI snaps (38 tracked PNGs changed;
dialog/onboarding-agents snaps are gitignored).

Windows zips refreshed from green CI 51637441746
at `8f42c37` (linux + windows success, bundled
kokod `04b022b`), single-entry, `unzip -t` clean,
sha256-verified — these supersede the `14d1753`
zips and include onboarding-r21, scrollfix, and
all r22 lanes:

- `~/workspace/koko-rune-windows-single.zip`
  54,217,552 B sha256
  `6856f9a7c0059188b806bb38e5283f84d8bb8ddd493b2fde16f0ab5887764d75`
  (single `koko-rune.exe` 137,800,192 B, kokod
  embedded, own KokoRune data/port/token, v1
  `~/.koko` never read)
- `~/workspace/koko-rune-windows-installer.zip`
  58,727,066 B sha256
  `ec28cdf93a69ca5aa4b4ce922088584e9360a8c5d664ca1a63326d886439ec4c`
  (single `koko-rune-setup.exe` 59,261,602 B,
  per-user Inno Setup, no admin)

Origin main moved during the CI wait (`8f42c37` ->
`1913c2f`: dock-r23, behav-r24, parity-r24); this
report commit rebased onto it, keeping the r24
lane's `parity/find*.png`. Measure and zips above
are `8f42c37` exactly; re-measure + zip refresh at
`1913c2f` or later head owed to the next finisher.

Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
Literal 100.00% not reachable (text AA/LCD
fringe); do not promise it.

## r25 merge: `2962731` -> `3a08825` — 2026-12-25

Latest koko main re-verified unchanged at merge and
at report time: `04b022b1c907021d032c49e50e300ce0875c1948`
(v0.4.5); no pin/refs/kokod chase owed. Merged all
three r25 lanes (off `2962731`) onto main, no
conflicts, keeping both sides: `feat/dock-r25`
`6d9ceb6` (search/button 1px geometry),
`feat/term-find-r25` `458f25f` (trailing +/panel
header ink), `feat/sweep-r25` `8fe4b9a`
(picker/general/onboarding/transcript). Head
`3a08825`.

Gate, local: `cargo fmt --check` clean, `cargo
clippy --workspace --all-targets -- -D warnings`
clean, `cargo test --workspace` green (297 + 11),
ohmyrust audit 0 errors / 56 warnings, normalized
score 96. CI 51656971892 at `3a08825`: linux +
windows success (bundled kokod `04b022b`, daemon
smoke, upgrade smoke, silent install/uninstall).

Exact measure from CI 51656971892 linux `snaps`
(69 scenes), Δ8 whole-frame 1280x820, 48 frames,
unrounded per-frame, vs `parity/*/reference-04b022b/`:

- **18-surface mean 96.3057% — 3.6943 behind**
- **per-image mean 95.9930% — 4.0070 behind**

Up from `8f42c37` 96.2393 / 95.9157 (same refs;
delta includes r23/r24 landed since): dock
94.9448 -> 95.0551, onboarding 95.5525 -> 95.9115,
picker 96.0338 -> 96.1227, terminal 95.1496 ->
95.2238, find 95.3179 -> 95.3878, settings-general
95.7820 -> 95.8541, transcript 95.4899 -> 95.5597,
projects 95.3422 -> 95.4121, sidebar 97.6653 ->
97.7352, composer 97.7797 -> 97.8498. Worst surface
dock 95.0551, then terminal 95.2238, find 95.3878;
worst frame dock-editor-dark 94.1399; best composer
97.8498.

| surface | mean | light | dark |
|---|---:|---:|---:|
| composer | 97.8498 | 97.92 | 97.78 |
| sidebar | 97.7352 | 97.82 | 97.65 |
| settings-agents | 97.2657 | 97.43 | 97.10 |
| settings-accounts | 97.0334 | 97.12 | 96.94 |
| tasks | 96.9629 | 97.07 | 96.86 |
| schedules | 96.6590 | 96.83 | 96.49 |
| machines | 96.6348 | 96.75 | 96.51 |
| requests | 96.4582 | 96.57 | 96.35 |
| palette | 96.2119 | 96.36 | 96.06 |
| settings-appearance | 96.1645 | 96.23 | 96.10 |
| picker | 96.1227 | 96.24 | 96.01 |
| onboarding | 95.9115 | 96.35 | 95.48 |
| settings-general | 95.8541 | 95.98 | 95.72 |
| transcript | 95.5597 | 95.70 | 95.42 |
| projects | 95.4121 | 95.56 | 95.26 |
| find | 95.3878 | 95.54 | 95.23 |
| terminal | 95.2238 | 95.38 | 95.07 |
| dock | 95.0551 | — | — |

Dock tabs: files 95.5840 (95.76/95.41), notes
95.4400 (95.63/95.25), previews 95.2345
(95.45/95.02), pulls 94.9361 (95.11/94.76),
changes 94.9295 (95.13/94.73), history 94.7229
(94.97/94.47), editor 94.5391 (94.94/94.14).

Eye-checked `parity/dock-editor-dark.png` vs ref:
v1-like (Explorer/webhook.rs editor, syntax ink,
transcript column, sidebar projects); residual
glyph AA + sidebar truncation widths.
`parity/*.png` refreshed from the `3a08825` CI
snaps (48 tracked PNGs changed).

Windows zips refreshed from green CI 51656971892
at `3a08825` (linux + windows success, bundled
kokod `04b022b`), single-entry, `unzip -t` clean,
sha256-verified against the artifact copies:

- `~/workspace/koko-rune-windows-single.zip`
  54,224,051 B sha256
  `6ab09c5b84cf74d8eb578ed0c0d584b74d36a04fa4358a852f57acfe68bda0cf`
  (single `koko-rune.exe` 137,828,352 B, kokod
  embedded, own KokoRune data/port/token, v1
  `~/.koko` never read)
- `~/workspace/koko-rune-windows-installer.zip`
  58,725,405 B sha256
  `226cb553e22335ec5e2a858c998769c0b64a4ba5a5ec8c27939ab7d7754aa8ee`
  (single `koko-rune-setup.exe` 59,259,949 B,
  per-user Inno Setup, no admin)

Origin main moved during the CI wait (`3a08825`
-> `06e6585`: tasks-r25, onboarding-r25,
thread-r26, setpersist-r26 merges; the `8c84d1a`
CI linux job failed — not this lane's code);
this report commit rebased onto it. Measure and
zips above are `3a08825` exactly; re-measure +
zip refresh at current head owed to the next
finisher.

Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
Literal 100.00% not reachable (text AA/LCD
fringe); do not promise it.
