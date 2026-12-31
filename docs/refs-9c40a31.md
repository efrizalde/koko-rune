# Pin chase audit: koko `9c40a31` vs pin `44e1640` — 2026-12-31

Audit only (r67). Nothing in this branch moves the pin:
`src/bundle.rs` `KOKOD_PIN`, the CI bundled-kokod ref,
the refs workflows/harness and `parity/*/reference-44e1640/`
all still name `44e1640`. No refs were captured and no
parity number vs `9c40a31` exists.

Audited range: `efrizalde/koko`
`44e16407c58ee05702896b6c861ace88cb463a0e` (2026-12-30,
merge PR #2448, v0.5.7 bump; current landed pin) ..
`9c40a3120b0d0298e9dc5177c3b496a7c67ca0e2` (2026-12-31,
merge PR #2475). `44e1640` is an ancestor of `9c40a31`.

Already superseded: `git ls-remote` at audit time put
koko main at `bcc45bed4a60fb440a258389b20927f4d3430187`,
4 commits past `9c40a31` (PR #2479, desktop Projects
settings revamp, 9 files +1771/-98). A chase landing
after this audit must target `bcc45be` or newer, not
land `9c40a31` as "latest"; this doc is the exact delta
for the requested range only.

## Delta size

44 commits (28 non-merge + 16 merges: PRs #2449–#2462,
#2475, #2478, plus one `train-wt` merge), 30 files,
+2583/-193:

| Area | Files | +/- |
| --- | ---: | ---: |
| `crates/koko-drivers` | 7 | +1682/-20 |
| `crates/koko-daemon` | 12 | +602/-98 |
| `packages/koko-client` | 7 | +179/-40 |
| `crates/koko-store` | 1 | +87/-9 |
| `apps/mobile` (lockfile) | 1 | +19/-19 |
| `apps/gpuix` (desktop) | 1 | +11/-4 |
| `crates/koko-protocol` | 1 | +3/-3 |

Version: unchanged. Workspace `Cargo.toml` is still
0.5.7 at both ends, `releaseHistory.json` is untouched
(0.5.7 first, dated 2026-12-30), so a chase moves no
`APP_VERSION` and copies no new release-history entry.
No layout, theme, token or copy-surface redesign lands
in this range; it is behaviour fixes, mostly daemon.

## Desktop-visible changes (Rune owes UI/behaviour)

Only one desktop file changes
(`apps/gpuix/src/dock/Explorer.tsx`, +11/-4); the rest
of the visible delta is in shared `packages/koko-client`,
which desktop and mobile both draw from.

- Transcript retry row clears (#2478,
  `packages/koko-client/src/transcript.ts`): a turn's
  `provider_retry` notice drops on the first root output
  after it (assistant/tool) or on `turn_completed`, live
  and in the reload fold (`foldRetryNotices`); a failed
  turn keeps its row beside the failure. Rune port owed:
  same clearing in live apply + history fold, with the
  failed-turn and other-turn cases covered.
- Skill source label (#2450,
  `packages/koko-client/src/skillSources.ts`): any skill
  with `plugin` set now reads plain "Plugin"; the
  combined "Plugin · Personal" label is gone because the
  daemon lists one row per skill (below). Rune still has
  the old rule in `src/skill_text.rs` `source_label`
  (`Plugin · {own}` for non-`app` scope) — port owed,
  composer slash-menu surface.
- Denied Git status reads are remembered (#2462,
  `packages/koko-client/src/negativeCache.ts`):
  permission-denied / not-found failures join deleted
  folders in the shared negative cache — same bounded
  non-renewing window, account isolation, explicit
  Refresh bypass; a transient explicit answer ends the
  remembered denial, and a late reply from a previous
  account cannot refill or clear it. No negative-cache
  equivalent was found in Rune `src/` by grep; the lane
  must verify before assuming.
- Explorer search shares the folder miss window (#2475,
  `Explorer.tsx`): the timed `files.search` refresh is
  skipped while the root folder's miss is remembered;
  typed search stays explicit and always asks. Depends
  on the negative-cache item above; no visual change.
- Auto read-only inspection runs without a card (#2461,
  drivers, ships via bundled kokod): Auto answers once
  for typed reads / scoped searches of named non-secret
  paths and allowlisted read-only execute segments
  (listing, inspection, read-only VCS/hosting queries,
  safe https GET, media probe), fail-closed on
  secret-named paths (incl. symlinks), mutation flags
  (incl. abbreviated), substitution/redirection/globs,
  recursive grep, reflog actions, numeric-host curl;
  never allow-always. No Rune UI owed — approval cards
  simply stop appearing for these — but it is a
  user-visible behaviour change to verify against the
  bundled daemon, not a silent daemon fix.

Daemon-only (arrives with bundled kokod, no Rune UI):
long ACP answers kept whole past the old 65,536-char
truncation, incl. refusal/resource text (#2449);
attachment validation — AVIF/HEIC must declare a real
`ispe` size within decode budget (#2451), blank/pointer
stubs keep specific errors past BOM/whitespace (#2454),
`.apng`/`.jpe`/`image/apng` claim their formats (#2456),
animated PNGs decode every frame (#2458); spawn
preludes and project-memory warm bounded at 10s,
detached past the wait, ready-index-only reads (#2455,
#2457); delegation stays running while queued/delegated
work will restart the agent, settles at once on
failure/interrupt (#2459); checkpoint baseline budget
covers lock queueing (#2460); one damaged
subagent-message record isolated instead of failing the
batch/list (#2453). Attachment error text and longer
answers surface through existing Rune rendering; no new
error surface is introduced.

Mobile-only: `apps/mobile/pnpm-lock.yaml` js-yaml
4.3.3 / ws 7.5.15+8.23.2 advisory bumps. No mobile UI.

## Protocol changes

No wire change. `crates/koko-protocol` diff is a doc
comment only (+3/-3) on `SkillInfo.plugin`: semantics
narrow from "comes from or is also installed as" to
"comes from", because `skills.list` now folds a
standalone copy into the plugin row (base-name match
plus description or file-content match, including
copies in another agent's folder; merge runs after
other-agent skills are added, `crates/koko-daemon/src/
rpc.rs` + `skills.rs`). Same fields, same RPC methods,
no new events. The ACP `wire.rs` change is internal
truncation removal, not koko protocol. Rune's
`skills.list` parsing needs no shape change; only the
label rule above.

## Refs needed for a chase

Standard set, re-captured at the new pin even though
most frames are expected byte-identical (same version
string, no layout/theme change): the six refs workflows
(sidebar, r2, r4, r5, dock, v052) producing the usual
60 frames at 1280x820 under `parity/*/reference-<pin>/`
(composer 4, dock 14, r4 12, r5 14, sidebar 2,
transcript 2, v052 12) with 7 manifests naming the new
`v1_rev`. Frames that could plausibly differ are only
where a seed exercises the delta — dock files (Explorer
miss window), transcript (retry row), composer (plugin
skill label) — and none of the current seeds obviously
do, so a byte-identical result is evidence, not an
assumption to skip capture. Parity must then be
re-measured against the new refs with the pin named;
the last measured figure remains vs
`reference-fa16153` and must not be quoted here.

The delta's real surfaces are stateful and will not
show in static seeded frames; they need behaviour
tests (or new seeded states) rather than more PNGs:
recovered vs failed provider-retry rows, plugin-skill
slash-menu label, deleted/denied-folder Explorer search
+ Git status refresh behaviour, and Auto read-only
commands running cardless while secret/mutating forms
still card.

Pin-move checklist when the chase lands (target
`bcc45be` or newer, per above): `src/bundle.rs`
`KOKOD_PIN`, `.github/workflows/ci.yml` bundled-kokod
checkout ref, `docs/bundled-kokod.md`, all
`tools/refs/capture-v1-*.sh` `V1_REV` + `capture-*.ts`
output dirs, six refs workflows (header, cache key,
artifact name), `tools/refs/README.md`, `.gitignore`
`reference-<pin>` whitelist. `APP_VERSION` /
`assets/release-history.json` move only if the target
pin carries a version bump — `9c40a31` does not.
