# Deliver r54 + measure-prep vs koko `a29d4c6` — 2026-12-28

Lane `feat/deliver-r54` off origin/main `ed716f2`
(r53 merged report; merged code head `2b0d2b8`).
koko main re-verified at lane start:
`a29d4c69c679027fd5a746fcc98b6c1097970745`
(v0.5.2, 360 commits ahead of `7d6028d`).
Pin, refs and bundled kokod remain `7d6028d`
(`7d6028db3a54f758dffb2b936c56197fc121367b`, v0.5.1)
in this lane — **every zip and number below is
pre-`a29d4c6` / stale vs latest**, named as such.
r53 parity stands as measured: 96.4069% 18-surface
mean / 96.0898% per-image mean vs `7d6028d` refs
(3.5931 / 3.9102 behind, worst dock 95.1386),
stale vs `a29d4c6`. No pin bump shipped without
its refs/port; the chase steps owed are spelled
out below so the next lane executes, not re-derives.

## Windows zips refreshed (pre-a29 pin)

Newest green windows CI at/after the r53 merged
code head: run 52175239553 on `2b0d2b8`
(branch `merge/r53`; linux success
21:37:37–21:42:58Z, windows success
21:37:32–22:48:37Z, 2026-12-27). Main-head run
52179145963 on `ed716f2` (docs-only r53 report
on top of `2b0d2b8`) was still in progress at
install, so the zips are `2b0d2b8` builds — named
as such, not `ed716f2`. Artifact `koko-windows`
copied byte-identical (sha256 matched
before/after copy) to:

- `~/workspace/koko-rune-windows-single.zip`
  60,915,988 B, sha256
  `f5c10edb301bc56da86d610119be899d05a97696b0e02ba839c3ade96e49fdb3`
  — exactly `koko-rune.exe` (155,810,816 B),
  double-click, bundled kokod auto-started, own
  KokoRune data/port/token. The full
  `7d6028db3a54f758dffb2b936c56197fc121367b`
  pin string is present in the exe bytes.
- `~/workspace/koko-rune-windows-installer.zip`
  65,456,200 B, sha256
  `362f52683918e1176658ca2197a5f977ce0fc0b89cc252a0201ed87b3f0721fe`
  — exactly `koko-rune-setup.exe` (65,989,386 B),
  per-user Inno Setup, no admin (payload
  compressed, pin string not plain in setup exe).

Supersedes the r53-measure zips from `30fb2c9`
(single `b361e398…` 60,870,270 B, installer
`3cf1039d…` 65,382,808 B); this clears the zip
refresh owed from the r53 merged head.

Bundled kokod built in CI from pin `7d6028d`
(`.github/workflows/ci.yml` checkout `ref:`
verified at the build head; `src/bundle.rs`
`KOKOD_PIN` same value) — **pre-`a29d4c6`, stale
vs latest koko main**. Windows job smoke
(embedded-kokod extraction under own KokoRune
bin dir, sibling sidecar, kokod upgrade path,
silent install/uninstall, no-JS/TS/Python gate)
green in that run. Both zips `unzip -t` clean,
single-entry, single PE (`MZ`) payload each,
unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.
Double-click single exe, no terminal/env; own
KokoRune data dir/port/token, v1 `~/.koko`
never read; `KOKO_URL`+`KOKO_TOKEN` remote
override spawns nothing.

## Owed: refs capture + measure at `a29d4c6`

Exact steps, mirroring the `7d6028d` chase
(`docs/refs-7d6028d.md`, `docs/v1-7d6028d-delta.md`).
Re-verify koko main first (`gh api
repos/efrizalde/koko/commits/main`); if it moved
past `a29d4c6`, chase the new head whole — pin,
refs and bundled kokod move together, never a
fake/stale bump. Delta audit first (360 commits:
a11y speech bulk, perf, repo clone, Storage
worktrees, sidebar worktree groups, skill
insert-as-text, image-preview region attach,
attachment budget, schedule steer-or-start,
attention recap, usage by-day, startup recovery,
onboarding default sidebar view, Git actions row
hidden, GitLab/Bitbucket pull rename, settings
skeletons, 1h cache-write/fast pricing — full
list `docs/report-r53-measure.md`); check v1
`PROTOCOL_VERSION` and seed/version strings
(`APP_VERSION` 0.5.1 -> 0.5.2 if v1 moved it).

1. **Pin lane** retargets, in one commit set:
   `src/bundle.rs` `KOKOD_PIN`,
   `.github/workflows/ci.yml` kokod checkout
   `ref:` (keep the v0.3.2 `b482d8f` upgrade-smoke
   checkout), `docs/bundled-kokod.md`. Windows CI
   must go green with `kokod_pin=<new full sha>`
   in the check-bundle log before any zip ships
   as new-pin.
2. **Refs lane** retargets the five refs workflows
   + harness: `.github/workflows/refs-sidebar.yml`,
   `refs-r2.yml`, `refs-dock.yml`, `refs-r4.yml`,
   `refs-r5.yml` (cache key
   `refs-addon-7d6028d-v1` -> `refs-addon-a29d4c6-v1`,
   artifact names `*-refs-7d6028d` ->
   `*-refs-a29d4c6`, header comments), the five
   `tools/refs/capture-v1-{sidebar,r2,dock,r4,r5}.sh`
   (`V1_REV=` full sha, `reference-7d6028d/` ->
   `reference-a29d4c6/`), `tools/refs/README.md`,
   and `.gitignore` whitelist
   (`!parity/**/reference-a29d4c6/*.png`, keep old).
   Trigger branch is `main` post-merge
   (`workflow_dispatch` + push on harness paths);
   on a lane branch, dispatch each workflow
   explicitly against the branch
   (`gh workflow run refs-r5.yml --ref <branch>`,
   likewise sidebar/r2/dock/r4) — push alone will
   not fire them off-main. ubuntu-22.04 Xvfb +
   lavapipe image, 60m timeout each; PNGs land
   from reviewed artifact downloads, never
   straight from CI.
3. **Frame count: 48** (24 light + 24 dark,
   1280x820), same set as `reference-7d6028d/`:
   sidebar 2 + transcript 2 (refs-sidebar /
   refs-r2), composer 4 (refs-r2), dock 14
   (refs-dock: changes/history/files/editor/
   pulls/previews/notes x2), r4 12 (settings
   general/appearance/agents/accounts, requests,
   schedules x2), r5 14 (projects, palette, find,
   terminal, tasks, machines, onboarding x2).
   File under
   `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-a29d4c6/`
   with the 6 `manifest.json` + READMEs; every
   manifest must carry `v1_rev
   a29d4c69c679027fd5a746fcc98b6c1097970745`
   (manifest writers: `cargo run -p xtask --
   manifest-{sidebar,r2,dock,r4,r5} ...`).
   New/changed v1 surfaces from the delta (repo
   clone, Storage worktrees, sidebar worktree
   groups, startup recovery, ...) have no seeded
   scene yet — add scenes + refs for them in the
   delta port lanes, do not silently keep the
   48-frame denominator as if it covered them;
   state the denominator every measure.
4. **Hash/pixel proof** vs `reference-7d6028d/`
   before measuring: byte-identical count,
   1-4px AA-noise count, real row/content changes
   named per frame (eye-check crops), seed-age
   label ticks called out as ageing, not code.
   No partial or wrong-surface frames filed.
5. **Measure**: seeded snaps from the newest
   green merged-main CI linux `snaps` artifact
   (state run id + head sha + scene count; refs
   are sparse-excluded locally, extract via
   `git archive` to scratch). Score each of the
   48 frames with `cargo run -p xtask -- compare
   REF NEW` (Δ8/255 whole-frame 1280x820,
   per-frame 2dp), aggregate 18 surfaces
   (dock = its 7 tabs, composer = draft +
   model-picker, settings split
   general/appearance/agents/accounts, rest
   single-surface pairs) — report 18-surface mean
   AND per-image mean, how far behind, worst/best
   surface and frame, measured pin explicit.
   Cross-check the method first: re-running over
   the same snaps vs `reference-7d6028d/` must
   reproduce 96.4069 / 96.0898 before any
   `a29d4c6` number is quoted. Eye-check the
   worst frame side-by-side
   (`cargo run -p xtask -- side-by-side REF_L
   REF_D NEW_L NEW_D OUT.png`); residual named
   honestly (text-AA floor, `docs/text-aa.md`),
   literal 100 not promised.
6. **Deliver again** after pin+refs land: refresh
   both zips from the first green windows CI at
   or after the pin-bump head, verify single-entry
   + sha256 + sizes + `kokod_pin=<new sha>` in the
   job log, name the build head (docs-only head
   on top named as such, not dressed as the build).
