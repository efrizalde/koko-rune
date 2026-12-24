# Report: round-17 merge — 2026-12-24

Merged to main `5511162` (from `a4708ca`):
`feat/refs-8b581ff` `de17c8b` (pin/refs/bundled
kokod chased to latest koko main `8b581ff`,
48 reference frames filed), `feat/theme-studio-port`
`1a66ccc` (color theme catalog, picker, appearance
pages; its CI 51565135012 linux + windows success),
`feat/term-find-proj-r15` `09b5fe5` (CI 51556708728
success). Latest koko main re-verified `8b581ff`
at merge time; every number below is vs the
`8b581ff` refs, not a stale pin.

Gate: `cargo fmt --check` clean locally; merged-main
CI 51573640162 linux success (fmt, clippy
`--workspace --all-targets -D warnings`,
`cargo test --workspace`, snap capture). Local
clippy/test were cut short under swarm load
(1.5 CPU, prior lane's test still holding the
worktree lock); CI linux is the gate of record.

## Exact measure vs 8b581ff refs

Seeded snaps from merged-main CI 51573640162 linux
`snaps` artifact (69 scenes, `--scale 1`), Δ8
whole-frame 1280x820, 48 frames, per-frame 2dp,
vs `parity/*/reference-8b581ff/`:

- **18-surface mean 95.3137% — 4.6863 behind**
- **per-image mean 95.1629% — 4.8371 behind**

(Refs lane measured 94.9216 / 94.7160 vs 8b581ff
before the theme port landed; settings-appearance
76.970 -> 79.835 is the gain.) Per surface:
composer 97.780, sidebar 97.665, settings-agents
97.260, settings-accounts 97.030, tasks 96.965,
schedules 96.660, machines 96.630, onboarding
96.540, requests 96.385, palette 96.060,
settings-general 95.785, picker 95.580, transcript
95.390, projects 95.245, find 95.185, terminal
94.940, dock 94.7107 (files 95.305, notes 95.265,
pulls 94.605, changes 94.600, previews 94.555,
history 94.425, editor 94.220 worst tab;
editor-dark 93.80 worst non-appearance frame),
settings-appearance 79.835 worst surface
(light 81.12, dark 78.55 worst frames).

Eye-checked settings-appearance light vs ref:
v1-like — All/Theme/Background/Interface/Workspace
tabs, 64px theme cards, Color theme catalog with
Koko Bone selected. Remaining visible delta: an
extra "Window material" heading row shifts the
pane down vs v1 (toggle sits left, no heading),
and share/+ icons plus Customize/Copy code are
missing (theme-studio owed slices,
`docs/theme-studio-port.md`). `parity/*.png`
refreshed from these snaps (4 changed:
settings-appearance + terminal, both themes).

## CI + windows deliverables

Merged-main CI 51573640162 linux success; windows
still in progress at report time (bundled-kokod
build step, pin-change cache miss; the refs-lane
and `a4708ca` windows jobs are equally long).
Workspace zips are therefore still the round-16
pair from CI 51561609231 at `6f6c43e` (bundled
kokod `5c88952`, hashes in
`docs/report-r16-merge.md`) — refresh
`~/workspace/koko-rune-windows-single.zip` +
`-installer.zip` from the `koko-windows` artifact
of the first green CI at/after `5511162` and
record size/sha256 here. The refreshed pair will
carry bundled kokod `8b581ff` (0.4.4) embedded,
own KokoRune data/port/token, v1 `~/.koko` never
read, single-entry, no JS/TS/Python.

Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
Literal 100.00% is not reachable (text AA/LCD
fringe + brand glyphs); do not promise it.

## Round-17b: syntax/backdrop + palette/search + appearance

Merged to main `dacbbc6`: `feat/theme-syntax-backdrop-r17`
`f72d261` (curated/derived syntax slots into dock editor,
derived ANSI terminal palette + OSC 4/10/12 reporting,
window backdrops: per-variant config in
`theme-studio.json`, Background page, gradient/live frame
math under scrim; image kind paints surface tint until
Rune exposes an image layer), `feat/appearance-parity-r17`
`7e954fe`, `feat/theme-palette-search` `ad25505` (palette
Themes group, Clear background, settings search ids/
deep-link pages, translucent composer, sidebar opacity
default 80). Theme studio sheet/import-export lane still
in flight; dock-editor r17 lane produced no commit.

Exact measure vs `8b581ff` refs, snaps from main CI
51578734733 linux success (69 scenes), Δ8, 48 frames:

- **18-surface mean 95.7109% — 4.2891 behind**
- **per-image mean 95.4608% — 4.5392 behind**

settings-appearance 79.835 -> 86.985 (light 87.38,
dark 86.59) from the heading/window-material fixes;
every other surface unchanged at 2dp from the round-17
table (composer 97.780, sidebar 97.665, dock 94.7107,
editor-dark 93.80 worst non-appearance frame).
Eye-checked appearance light vs ref: v1-like; remaining
delta is share/+ icons, Customize/Copy code (studio
lane), and the Advanced row suffix. Windows job still
in progress at measure time; zips refresh from the
first green windows CI at/after `dacbbc6`.

## Round-17c: studio sheet + importers + extraction + dock

Merged to main `6ab4f13`: `feat/theme-studio-sheet`
`b7548b8` (studio sheet, custom `themes/*.json`
persistence, `koko-theme-v1:` share codes,
Codex/VS Code/Zed/Ghostty/base16 importers, palette
extraction + Match theme to background) and
`feat/dock-editor-r17` (dock editor/history parity).
All theme-studio slices 1-9 now have a landed core;
named remainders in `docs/theme-studio-port.md`
(PNG/JPG extraction decode, image backdrop layer,
theme fonts, slice-1 remainder items).

Exact measure vs `8b581ff` refs (koko latest main
re-verified `8b581ff`), snaps from main CI
51584262151 linux success, Δ8, 48 frames:

- **18-surface mean 95.7056% — 4.2944 behind**
- **per-image mean 95.4604% — 4.5396 behind**

settings-appearance 86.875 (light 87.28, dark 86.47;
share/+ icons and Customize/Copy code now present,
eye-checked v1-like), dock 94.725 (editor 94.26,
editor-dark 93.82 worst non-appearance frame),
composer 97.780, sidebar 97.665, settings-agents
97.260, tasks 96.965, settings-accounts 97.030,
schedules 96.660, machines 96.630, onboarding 96.540,
requests 96.385, palette 96.060, settings-general
95.785, picker 95.580, transcript 95.390, projects
95.245, find 95.185, terminal 94.940.

Windows zips refreshed from green main CI 51573640162
at `5511162` (linux + windows success, bundled kokod
`8b581ff`): `~/workspace/koko-rune-windows-single.zip`
53,949,911 B sha256
`8da72d01729cfd2fd3beb112ec75ff5286fe42c67c98600f24009dd71f4a118d`
(single `koko-rune.exe` 136,916,992 B) and
`~/workspace/koko-rune-windows-installer.zip`
58,565,164 B sha256
`22536de2a6a20b98f7023064df2cb1fa6b2e1e361ddc368403f47f9030adfaee`
(single `koko-rune-setup.exe` 59,099,744 B), both
`unzip -t` clean, no JS/TS/Python. Newer main windows
jobs (studio/syntax/backdrop lanes) were still building
at refresh time; re-refresh from the first green
windows CI at/after `6ab4f13`. Unsigned, device test
still zero, not release-ready.
