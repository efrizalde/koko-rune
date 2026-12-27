# Settings r46: Storage factory reset (vs koko `7d6028d`)

Base `09a1116`, branch `feat/set-r46`. v1 main re-verified
`7d6028d` at dispatch.

## Audit (owed list verified in code)

- Shortcut recording/rebind registry: already real
  (`src/keybindings.rs`, recorder + conflict + unassign +
  `koko.keybindings` device pref).
- Notification rows: already real (daemon fields, pull
  follow prefs, test notification post).
- Window material: persisted/read real; OS translucency
  effect still owed (substrate).
- Icon set: cards paint, pick records only — v1 is six
  predownloaded artwork sets + downloadable packs
  (`icons/iconSets.ts`, `iconPacks.ts`); not one slice.
- Composer style: shape persists (`composer.shape`) and
  reads back; flat/legacy paint effect + translucent
  effect still owed.
- Popover selects: still cycle-on-press repo-wide.
- Storage factory reset: **absent entirely** — this slice.

## Became real

- Storage gains the v1 "Reset Koko" section (copy
  verbatim, `onThisComputer` per OS), hidden while
  `KOKO_URL` names a remote daemon (v1 `canFactoryReset`).
- Two-step 448px dialog (v1 `FactoryReset.tsx`): "Reset
  Koko?" No/Yes, then type `reset` (case/space-insensitive,
  mono field, placeholder, Enter submits, Escape closes)
  enables destructive "Erase and restart". Running: busy
  button names the phase, dialog undismissable; failure
  returns to the type step with the reason under the
  field, nothing erased. Spoken announcer (v1
  `factoryResetSpoken`) as a polite live region.
- Run (v1 `factoryResetRun.ts` + `factoryReset.ts` on
  rune's single root): thread stops our daemon
  (`daemon.info` probe, `daemon.shutdown`, pid/port wait
  30s, kill + 5s, v1 refusal copy), writes the one-use
  temp marker (`koko-factory-reset-<uuid>.json`, 2min
  TTL), respawns this exe with `KOKO_FACTORY_RESET`, and
  quits. Spawn failure removes the marker: "Koko couldn't
  restart itself (…). Nothing was erased."
- Fresh copy runs `run_pending_reset` first in `main`
  (before single-instance/anything opening the root):
  takes the marker (temp-folder + name + freshness
  checked, used up), waits for the asking window (20s),
  `safeToErase` guard (absolute, not root, holds neither
  home nor the exe — a misset `KOKO_RUNE_HOME` is
  refused), erases the whole `KokoRune` root with
  12x250ms retries, starts at onboarding. Machine tokens
  live inside the root, so the erase forgets them.
- Deviations named: env var not deleted in-process
  (`#![forbid(unsafe_code)]`; marker is one-use/expiring
  and kokod spawns strip it), pid liveness via
  `kill -0`/`tasklist` (no libc/windows crate), phase
  "Closing other windows…" named only until daemon stop
  (single-instance: no other window exists), no
  keychain token leg (none in rune yet), collapse/swap
  motion not ported.

## Left

- Icon packs artwork/download, popover select menus,
  window-material OS effect, composer flat/legacy +
  translucent paint effect, deep panes/hardcoded reads
  beyond this audit.
- No storage parity scene carries the reset section yet;
  no Δ8 claim. Device test owed (destructive path).
  Not release-ready: unsigned, no device test.
