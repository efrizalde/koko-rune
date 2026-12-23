# v1 pin bump plan: refs capture + bundled kokod, `b482d8f` → `8e4c057`

Audit only (2026-12-23). No v1 code was cloned, built, or run; nothing
in `~/workspace/koko-v1-audit` was touched; no CI was triggered and
nothing was pushed or committed. v1 evidence is from the GitHub API
(commit/tree/blob comparison plus targeted file reads at the new pin).
This file is the plan; the edits below are **not** applied.

## Pins

| | old | new |
| --- | --- | --- |
| full sha | `b482d8f493096d9081b78b3f6c6bad2edab4e5f8` | `8e4c057e07a7ae309201960f01e203c30782d128` |
| short | `b482d8f` | `8e4c057` |
| version | v0.3.2 (PR #1131, release bump) | 0.4.0 (PR #1600, README/Lime screenshots; workspace `Cargo.toml` version `0.4.0`) |
| relation | — | 1003 commits ahead, 0 behind; `main` == `8e4c057` at audit time |

## koko-rune state at audit time

- `main` = `7b70a6b`, clean vs `origin/main` except two untracked
  sibling-lane docs (`docs/v1-8e4c057-desktop-delta.md`,
  `docs/v1-8e4c057-rpc-delta.md`, not this lane's) plus this file.
- Latest CI: run `51226156527` (CI, `main` @ `7b70a6b`) **in
  progress**; previous `main` run `51211587743` success. Three lane
  CIs also in progress (`feat/r5-settingsdark`,
  `feat/r5-transcript3`, `feat/r5-findpalette`). Last refs workflow
  runs are the 2026-12-22 `refs-r5` ones (success after two
  failures); no refs run is current.
- The five refs workflows trigger on push only to stale lane
  branches, all fully merged (0 ahead of `main`):
  `feat/refs-b482d8f` (99 behind), `feat/refs-r2` (90),
  `feat/r3-dock` (76), `feat/r4-refs` (55), `feat/r5-parity` (40).
  A pin bump pushed to any of them would capture with an old
  harness/xtask. Use one fresh branch (below) or `workflow_dispatch`
  from the bump branch.

## What actually moved in v1 (tree/blob diff, API)

Blob-level: 4689 → 4979 files; 296 added, 6 removed, 905
changed, 3778 unchanged. Relevant slices: `apps/gpuix` 384 changed
+ 132 added, `packages/koko-client` 78 + 24, `crates/koko-daemon`
144 + 20, `crates/koko-protocol` 22 + 2, `crates/koko-store` 15 + 3.
Removed: 4 icon artwork packs (`anime/clay/kawaii/kubai`), one
README png, one ACP flavor (`glm.rs`). Nothing the harness names by
path was removed or renamed.

Unchanged, byte-identical between pins (verified):

- `apps/gpuix/package.json` — `pnpm@11.25.0`, `@gpuix/native` and
  `@gpuix/react` `0.11.0`; `apps/gpuix/pnpm-lock.yaml` also
  unchanged, so `pnpm install --frozen-lockfile` and the CI
  bun 1.4.3 / pnpm 11.25.0 pins stay correct.
- `rust-toolchain.toml` — channel `1.99.1`; workspace
  `rust-version = "1.89"` (only `Cargo.toml` diff is the version
  bump). Refs CI Rust 1.97.1 (GPUIX fork toolchain) and kokod build
  Rust 1.100.1 both remain valid.
- `.github/workflows/gpuix-platforms.yml` — identical, so
  ubuntu-22.04, the apt line, Xvfb `-extension Composite`, bun
  1.4.3, fork toolchain 1.97.1 all stay the proven capture image.
- `apps/gpuix/native/update.sh` — identical; still builds the fork
  addon into `native/build/gpuix-native.*.node`,
  `KOKO_NATIVE_CHECKS=0` still honored.
- `crates/koko/Cargo.toml` + `crates/koko/src/bin/kokod.rs` —
  package `koko`, bin `kokod` → `koko_daemon::run()`, unchanged.
  `Cargo.lock` did change (daemon dep graph moved).
- Entry point `apps/gpuix/src/main.tsx` still exists (small diff:
  shared panel-width siblings); `apps/gpuix/scripts/` still exists
  as the copy-in target; `@gpuix/react/automation` `launch` is
  still the driver API shape the TS files use (package version
  unchanged).

Changed, load-bearing:

- **`apps/gpuix/native/FORK`**: fork `commit` `10cc0dd…` →
  `4138fba0de96796ce64aa4e25636446e0297e373`, zed
  `ef86db8…` → `7e21dd48f4e73d42597ed7d97802949e7bc23835`
  (`web-follow`; upstream still `@gpuix/native@0.11.0`). The
  reference renderer is a different binary. See the stale-addon
  risk below — this is the single easiest way to silently capture
  0.4.0 UI with the 0.3.2 renderer.
- **Protocol**: `PROTOCOL_VERSION` is still `1` in both
  `packages/koko-client/src/types.ts` and the daemon. No RPC method
  was removed; 13 added (`files.search_content`, `git.push_cancel`,
  `git.switch_branch`, `peer.schedules.list`,
  `projects.members.cancel`, `queue.set_paused`, `threads.aside`,
  `threads.goal.{get,set,clear}`, `threads.prewarm{,_cancel}`,
  `threads.suggest_replies`). Most are feature-gated on
  `daemon.info.features`, which the seed omits — keep it that way.
- **kokod CLI/files** (`crates/koko-daemon/src/lib.rs` at new pin):
  `--port/--bind/--data-dir/--desktop-startup-id` unchanged
  (startup id still `[A-Za-z0-9_-]{1,128}`; bundle.rs's
  `koko-rune-<pid>-<hex>` fits), env `KOKO_PORT/KOKO_BIND/
  KOKO_DATA_DIR/KOKO_ADVERTISE_URL` unchanged, publishes
  `daemon.port`/`daemon.listen`/`desktop.port` + startup
  announcement, `/ws` route unchanged. New flags
  (`--check-settings`, `--recover-settings`, `--login-service`)
  don't affect the bundle. `daemon.token` filename is referenced
  the same way by the v1 shell.
- **Capture env vars** still read at the new pin (spot-verified in
  source): `GPUIX_BACKGROUND`, `KOKO_APPEARANCE`,
  `KOKO_CLIENT_CONFIG_DIR`, `KOKO_DATA_DIR`, `KOKO_ENVIRONMENT_NAME`,
  `KOKO_GPUIX_CREDENTIALS_DIR`, `KOKO_GPUIX_THREAD`, `KOKO_GROUPS`
  (gate is still daemon ≥ 0.15.0 — 0.4.0 still fails it, keep
  `KOKO_GROUPS=1` in capture-r5), `KOKO_ONBOARDING`,
  `KOKO_REDUCED_MOTION`, `KOKO_OPAQUE` (material.ts capture mode),
  `KOKO_URL`+token (configured-endpoint path still bypasses daemon
  restart logic; protocol check only). `KOKO_WINDOW_MATERIAL` /
  `KOKO_WINDOW_SIZE` not individually re-verified (code-search rate
  limit); material/window code changed, so treat as verify-on-first-
  capture — a wrong material/size shows in the PNG/manifest IHDR.
- **Composer-choice seed** still lands: `shell/persist.ts` still
  uses `<KOKO_DATA_DIR>/gpuix-ui.json` when both `KOKO_URL` and
  `KOKO_DATA_DIR` are set (the harness sets both), key
  `koko.composer.choices` unchanged. `DraftChoices` gained optional
  fields (`group`, `roots`, `machines`, …) and no longer has
  `baseBranch` — the seeded extra field is inert, but drop it and
  add `group: null` to match `initialData`.
- **Testids**: every static probe id in `tools/refs/capture-*.ts`
  was found at the new pin in its owning component, including the
  ones that moved files: `approval-panel`/`approval-row-<n>`
  (`requests/ApprovalCard.tsx`), `heading-project{,-free}` +
  `draft-hero` (`draft/Headline.tsx`), `diff-source-commit`
  (via `kit/Segmented.tsx` `${testId}-${value}`), `task-row-<id>`
  (`tasks/TaskList.tsx`, seed id `task-ALP-14` still matches),
  `file-editor`, `pr-row-<number>` (repo-less form kept),
  `model-tab-<kind>:<instance>` (`composer/ModelRail.tsx`),
  `network-intro{,-later}`, `rail-{tasks,schedules,settings}`
  (dynamic `rail-${page}`), dock `dock-add-<panel>` /
  `dock-tab-<panel>` / `dock-tab-close-<panel>` with panel ids
  `changes/explorer/links/artifacts/notes` unchanged,
  `settings-tab-<tab>` with tab ids
  `general/appearance/agents/accounts/machines` unchanged,
  `thread-find-result-<i>`, `turn-row:<id>`, `artifact-<seq>`,
  `dock-note-<id>`, `schedule-row-<id>`. Probe failure remains
  fail-closed (debug PNG + throw), so a missed rename cannot file
  a wrong reference — it can only block the lane.

## Hardcoded pin/version/path inventory

Functional (must change for the bump to mean anything):

1. `tools/refs/capture-v1-{sidebar,r2,dock,r4,r5}.sh` —
   `V1_REV=b482d8f4930…` (one per script; sidebar line 22, r5
   line 20, others line 19). Everything downstream (checkout,
   manifest `v1_rev`) derives from this.
2. `.github/workflows/ci.yml` windows job — checkout
   `ref: b482d8f4930…` for `efrizalde/koko` into `kokod-src`
   (line 111) + comment. This is the bundled-kokod pin.
3. `src/bundle.rs:56` — `pub const KOKOD_PIN: &str = "b482d8f4930…"`,
   printed as `kokod_pin=` by `--check-bundle`. Must move in the
   same commit as ci.yml or the smoke output lies.
4. `xtask/src/seed.rs` — `"version": "0.3.2"` ×3 (`daemon.info`,
   `network.status` self + member). `protocol_version: 1` stays.

Naming / output layout (must change or new refs overwrite/confuse
the old gate):

5. `tools/refs/capture-{r2,dock,r4,r5}.ts` — output dirs
   `reference-b482d8f` (r2 has two: transcript + composer).
6. `tools/refs/capture-v1-sidebar.sh` — default out
   `parity/sidebar/reference-b482d8f` (other scripts default to
   `parity/` and let the TS/manifest layers add the leaf).
7. `xtask/src/parity.rs` — `reference-b482d8f` joins in
   `manifest_r2` (×1, per-surface), `manifest_dock`,
   `manifest_r4`, `manifest_r5`; side-by-side labels
   `v1 b482d8f reference - {light,dark}`. (`manifest_sidebar`
   takes the dir as-is; no leaf there.)
8. `.gitignore` — `!parity/**/reference-b482d8f/*.png` is the only
   thing making ref PNGs committable (`*.png` is ignored). Add the
   `reference-8e4c057` twin or the new PNGs silently won't stage.
9. `.github/workflows/refs-*.yml` (×5) — cache key
   `refs-addon-b482d8f-v1` (×2 per file: restore + save), artifact
   names `{sidebar,r2,dock,r4,r5}-refs-b482d8f`, push-branch
   filters (stale, above), header comments. `refs-b482d8f.yml`
   also has the pin in its filename, workflow `name:`, and its
   own path trigger.
10. `parity/{sidebar,transcript,composer,dock}/reference-b482d8f/
    README.md` + all six `manifest.json` (`v1_rev` full sha) —
    historical evidence; do not edit. New dirs get their own.

Docs/comments (update when the new refs land; old docs stay as the
record of the old gate):

11. `tools/refs/README.md`, capture script/TS header comments
    (`b482d8f`, `v0.3.2`, doc links), `docs/bundled-kokod.md`
    (pin + version), `AGENTS.md` (base v0.3.2 ×3), `README.md`
    (v0.3.2), `docs/port-map.md` / `docs/rune-port.md` gate
    statements, `xtask/src/seed{,_dock,_r4,_r5}.rs` shape-provenance
    comments, `src/*.rs` provenance comments (bundle.rs header is
    the only functional-adjacent one). `docs/refs-*-b482d8f.md`
    (×5) stay untouched as history; write `docs/refs-*-8e4c057.md`
    siblings. Historical `b482d8f` mentions in other docs
    (`dock-rpc`, `machines-rpc`, `projects-r3`, `r4-settings`,
    `r5-tasks`, `search-r5`, `terminal-r5`, `text-aa`,
    `r1-sidebar-audit`, `palette-commands`) are provenance, not
    pins — leave them.

Not pins (verified, no edit): bun 1.4.3, pnpm 11.25.0, Rust
1.97.1/1.100.1, ubuntu-22.04 + apt line, Xvfb flags, port 44173,
1280×820, seed ids/titles/timestamps, fakedaemon profiles
(`sidebar/full/composer/r4/r5`), RPC verification greps in the
shell scripts (all named methods still exist), `--check-bundle`
assertions in ci.yml (`protocol_version=1`, port ≠ 4173, own data
dir), `build.rs` (`KOKOD_BUNDLE_PATH` staging is pin-agnostic).

## Seed/fixture assumptions to re-check at 0.4.0

The seed is the contract; v1's types moved under it. New required
fields the seed currently omits (JS tolerates `undefined`, but
panes may paint differently — add them explicitly):

- `ProviderStatus.supports_fork: boolean` — add to
  `provider_status` in `xtask/src/seed.rs`.
- `Project.brief_in_all_threads: boolean` — add `false` in
  `projects()`.
- `Settings.background.prewarm_first_turn: boolean` — add `false`;
  this also keeps the new `threads.prewarm` RPC (and its generic
  `{}` reply) out of the composer scene. Prewarm only fires with
  draft text, but don't rely on that.
- `daemon.info.features` — add explicit `"features": []` so every
  feature gate (goal, aside, search-content, roots, queue-hold…)
  stays off deterministically instead of by absence.
- Bump the three `"0.3.2"` seed versions to `"0.4.0"` so version-
  gated UI (update surfaces, machines version column) matches the
  app being captured. Keep `KOKO_GROUPS=1` (0.4.0 < 0.15.0 gate).

Assumptions that still hold: thread/project/transcript shapes
(new Thread fields all optional), `threads.get` pending approvals
+ `notes: null`, schedules/tasks/terminal/find shapes (new fields
optional), dock seed shapes (`Diff`, git status/log, files, PRs —
`github.pr.list` result still `pull_requests[]`, pagination via
optional `next`), accounts/settings required fields from b482d8f,
generic `{}` / `{items: []}` fallbacks for unseeded methods (no
method was removed; new boot-time calls, if any, will surface in
the fakedaemon log — read it before filing PNGs, per existing
practice). Scene-content risk is visual, not structural: 364
changed files under `apps/gpuix/src` means sidebar/transcript/
composer/dock/settings geometry, icon packs (4 removed), and
defaults may all have drifted; every Δ8 number resets and the
judging bars in `docs/refs-*-b482d8f.md` need re-deriving by eye,
not carrying over.

## Exact edit list (in order)

Branch: `feat/refs-8e4c057` off current `main`. One branch for all
five captures so harness/xtask/seed are one version.

1. `tools/refs/capture-v1-*.sh` (×5): `V1_REV=8e4c057e07a7ae309201960f01e203c30782d128`;
   header comments `b482d8f (v0.3.2)` → `8e4c057 (v0.4.0)`, doc
   links to the new docs; sidebar default out →
   `parity/sidebar/reference-8e4c057`.
2. Stale-addon guard in the same five scripts (new): the current
   `ls native/build/gpuix-native.*.node` existence check reuses a
   cached addon across pin bumps. Record the FORK commit the addon
   was built from (e.g. `native/build/.refs-fork-commit`, written
   after `update.sh`) and rebuild when it differs from
   `sed -n 's/^commit=//p' native/FORK`; `SKIP_ADDON_BUILD=1`
   bypasses as today. Without this, a warm local `REFS_WORK`
   (`~/.cache/koko-rune-refs/koko-v1`, checkout moves but
   `native/build` survives) captures 0.4.0 with the b482d8f
   renderer and nothing fails.
3. `tools/refs/capture-*.ts` (×5): header pin comments;
   `reference-b482d8f` → `reference-8e4c057` output dirs
   (r2 ×2, dock, r4, r5); capture-r2 composer-choices seed: drop
   `baseBranch`, add `group: null`.
4. `xtask/src/parity.rs`: four `reference-b482d8f` joins →
   `reference-8e4c057`; side-by-side labels → `v1 8e4c057 …`.
5. `xtask/src/seed.rs`: three `"0.3.2"` → `"0.4.0"`;
   `supports_fork`, `brief_in_all_threads`,
   `background.prewarm_first_turn: false`, `daemon.info`
   `"features": []`; provenance comments `at b482d8f` →
   `at 8e4c057` (seed.rs, seed_dock.rs, seed_r4.rs, seed_r5.rs).
6. `.gitignore`: add `!parity/**/reference-8e4c057/*.png` (keep
   the b482d8f line while old refs remain).
7. `.github/workflows/refs-*.yml` (×5): cache key →
   `refs-addon-8e4c057-v1` (both occurrences per file — this is
   what stops CI restoring the old fork addon; the cache path
   `~/.cache/koko-rune-refs/koko-v1/apps/gpuix/native/build`
   itself is unchanged), artifact names → `*-refs-8e4c057`,
   push branches → `[feat/refs-8e4c057]`, header comments.
   Rename `refs-b482d8f.yml` → `refs-sidebar.yml` (workflow
   `name: refs-sidebar`, path trigger updated) so no filename
   carries a stale pin; the other four filenames are pin-free.
8. Kokod pin, same commit as each other:
   `.github/workflows/ci.yml` checkout `ref:` →
   `8e4c057e07a7ae309201960f01e203c30782d128` + comment;
   `src/bundle.rs` `KOKOD_PIN` + header comment;
   `docs/bundled-kokod.md` source line. No other ci.yml/bundle
   change: protocol assertion, spawn args, endpoint files, and
   installer layout are all still correct at the new pin.
9. Capture (CI, ubuntu-22.04): dispatch all five refs workflows
   from the bump branch; review artifacts by eye against the
   judging bars before filing; land PNGs + manifests under
   `parity/{sidebar,transcript,composer,dock,r4,r5}/
   reference-8e4c057/` with fresh README/manifest per dir
   (manifests are generated with the new `V1_REV` automatically).
   Keep `reference-b482d8f/` until the new gate is accepted, then
   delete in a separate commit so Δ8 history stays attributable.
10. Docs after capture: `docs/refs-{sidebar,r2,dock,r4,r5}-
    8e4c057.md` (scene/seed/judging-bar, re-derived geometry —
    do not copy b482d8f numbers), `tools/refs/README.md` pin +
    doc links, `AGENTS.md`/`README.md` base version,
    `docs/port-map.md` gate re-baseline. Old refs docs untouched.

## Risks

- **Silent wrong-renderer capture** (highest): FORK commit moved;
  cache key + local addon reuse both default to the old binary.
  Mitigated by edits 2 + 7; verify the first CI log shows an
  addon build, not a cache hit, on every refs workflow.
- **Visual drift is the point, and it's large**: 1003 commits,
  364 changed gpuix src files, icon packs removed, shared panel
  width, new settings sections. Expect every surface's Δ8 to drop
  and some seeded scenes to need re-framing (sidebar row stack,
  picker contents, dock defaults). Budget parity-lane work after
  capture; do not present re-capture as re-parity.
- **New boot RPCs / shape drift**: no method removed and feature
  gates default off, but unseeded new calls answer `{}`; first
  capture's fakedaemon logs + debug PNGs are the check. The
  shell-script RPC greps only assert the old required set.
- **Bundled kokod upgrade path**: fresh-home CI smoke
  (`--check-bundle`) does not test an existing `%LOCALAPPDATA%\
  KokoRune\data` created by the 0.3.2 kokod being opened by the
  0.4.0 kokod (store changed 15 + 3 files; migrations are
  presumably forward-only, so downgrade after upgrade is the
  exposure). Add a manual/CI upgrade check before shipping the
  bumped installer; unsigned/SmartScreen status unchanged.
- **Windows kokod build**: daemon graph changed (144 files,
  `Cargo.lock` moved) but toolchain floor and bin/package names
  didn't; first windows CI on the bump branch is the proof.
  Payload size will move; single-exe/installer zips unchanged in
  layout.
- **Stale-branch capture**: dispatching refs workflows from the
  old lane branches (or merging the bump into them) captures with
  old xtask/seed. One fresh branch, edit 7's trigger update.
- **Version-gate surprises**: seed `0.4.0` + app 0.4.0 removes
  the version-mismatch surface the b482d8f capture also didn't
  have; `KOKO_GROUPS=1` must stay (0.4.0 < 0.15.0). WhatsNew/
  update prompts keyed on fresh scratch dirs are the remaining
  unknown — clean-frame probes (`network-intro`, error toast)
  don't cover a new dialog; eye-check first artifacts.
