# Pin chase r55: no move owed, kokod pin does not lag refs

Lane `feat/pin-r55` off `origin/main` `e59b61c`
(r54 merged, 96.4077/96.0904 vs `a29d4c6` refs),
2026-12-28.

## Fresh latest-koko check

`gh api repos/efrizalde/koko/branches/main` at
2026-12-28T00:51Z: still
`a29d4c69c679027fd5a746fcc98b6c1097970745`
(2026-12-27T18:49:10Z, "[desktop] feat(composer):
insert a skill's instructions as editable text
(#2112)", v0.5.2). Koko main has not moved past the
pin/refs rev, so no delta audit, pin bump, refs
re-capture, or bundled-kokod rebuild is owed this
round. Re-verified again 2026-12-28T00:58Z, still
`a29d4c6`; `origin/main` also unmoved at `e59b61c`.
Re-verify again at merge time; if it moves,
the chase is the usual whole move (pin + refs +
bundled kokod together).

## Reconciliation: the reported lag was a stale checkout

The lane brief said `KOKOD_PIN` in `src/bundle.rs`
is `7d6028d` while parity is measured vs `a29d4c6`
refs. That is not true on `origin/main` `e59b61c`;
it is true in the shared checkout
`~/workspace/koko-rune`, which sits detached at
`ed716f2` (r53 merged report, 34 commits behind
`origin/main`). At `ed716f2` both pin and refs were
`7d6028d` and the `a29d4c6` chase was still owed —
that is the state the brief read.

The chase landed in r54 and is already merged:
`933c575` "feat(pin): chase v1 a29d4c6 (v0.5.2),
bundled kokod + refs retarget" and `86a381e`
"feat(refs): file 48 a29d4c6 reference frames,
measure 96.4077/96.0904" are both ancestors of
`origin/main`. `docs/report-r54.md` records the
merged-main CI (`52189975954`) building the bundled
kokod from `a29d4c6` with
`kokod_pin=a29d4c69c679027fd5a746fcc98b6c1097970745`
in the job log, and the refreshed Windows zips
carrying the `a29d4c6` pin string with the old
`7d6028d` string absent.

## Pin-site audit on e59b61c (all aligned a29d4c6)

- `src/bundle.rs:56` `KOKOD_PIN` =
  `a29d4c69c679027fd5a746fcc98b6c1097970745`.
- `.github/workflows/ci.yml:171` bundled-kokod
  checkout `ref:` = same full sha.
- `docs/bundled-kokod.md` names the same sha
  (v0.5.2).
- All five `tools/refs/capture-v1-*.sh` `V1_REV` =
  same full sha; the five refs workflows carry
  cache key `refs-addon-a29d4c6-v1` and
  `*-refs-a29d4c6` artifact names.
- 48 PNGs under `parity/*/reference-a29d4c6/`;
  all 6 manifests carry `v1_rev` = same full sha.
- `src/whats_new.rs` `APP_VERSION` = `0.5.2`.
- Remaining `7d6028d` mentions outside `docs/` and
  `parity/` are historical provenance comments in
  `src/*.rs` (which v1 rev a ported behaviour was
  read from) plus the `.gitignore` whitelist for the
  retained `reference-7d6028d/` frames. No functional
  pin site lags; nothing to fix.

## Parity / owed

No code change, so parity stands at r54's exact
measure: 96.4077% 18-surface mean / 96.0904%
per-image vs `a29d4c6` refs, 3.5923 / 3.9096
behind, worst dock 95.1386. Denominator caveat
stands: the 48 seeded frames do not cover the new
`a29d4c6` surfaces (repo clone, Storage worktrees,
sidebar worktree groups, startup recovery, ...);
seeded scenes + refs for those remain owed, as does
Grope's device test. Not release-ready: unsigned,
no device test.
