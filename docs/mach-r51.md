# Machines background-sync + balancing prefs (r51 rescue)

Rescue of the uncommitted mach-r50 worktree (off
`3e9c4c7`, left unmerged in the r50 merge), ported onto
`origin/main` `82dbaa8` as `feat/mach-r51`. The patch
applied clean: `src/machines_rpc.rs` was unchanged
between the two bases, `src/settings.rs` had only the
storage-reclaim slice since. Audit fix on top (below).

rust-anything record: v1 judge re-read at koko
`7d6028d` (v0.5.1 = pin/refs/bundled kokod, re-verified
latest main 2026-12-27, no chase owed):
`apps/gpuix/src/settings/Machines.tsx`
(`BackgroundSync`, `Balancing`),
`apps/gpuix/src/machines/backgroundSync.ts`
(`parseBackgroundSyncMode`, key
`koko.machines.backgroundSync`),
`apps/gpuix/src/machines/balancePrefs.ts` (`read`,
`setBalancingEnabled`, `setMachineWeight`, key
`koko.machines.balance`), and
`packages/koko-client/src/machineBalance.ts`
(`MACHINE_WEIGHTS`/`MACHINE_WEIGHT_LABELS`). Both
sections were absent whole in Rune (no paint, no
prefs); they are per-device UI prefs, no daemon RPC.

## Landed (feat/mach-r51, off origin/main 82dbaa8)

- `src/machines_rpc.rs`: `MACHINE_WEIGHTS` (wire +
  label, v1 order), `machine_weight_index` (absent/
  unknown = Normal), `background_sync_light` (Light
  only when saved so, else Full), `parse_balance_prefs`
  (enabled only literally true, unknown weights
  dropped), `balance_prefs_json` (v1 saved shape).
- `src/settings.rs`: `background_sync_light` /
  `balance_enabled` / `balance_weights` state, loaded
  in `load_device_prefs_from` from `device-prefs.json`
  under the v1 keys; setters record patches and persist
  through `save_device_pref` (siblings kept, seeded
  scenes write nothing; same-value background pick is a
  no-op, Normal weight drops its entry, unknown weight/
  blank id record nothing — all v1).
- Paint in `machines_sections`, live-only and gated on
  more than one machine (one computer sees no setting,
  v1), after ClipboardAuto: "Background sync" section
  (Other computers row, Full/Light segmented,
  `machines-background-sync-mode`) and "New threads"
  section (Balance across machines switch,
  `machines-balance`; when on, one weight segmented per
  machine, `machine-weight-{id}`, local row titled
  "{name} (this computer)"). Copy verbatim from v1.
  Seeded machines snap (missing-Tailscale, not live) is
  unchanged, so parity frames do not move.
- Audit fix vs the r50 draft: v1's network-off branch
  (`status && !enabled`) shows Background sync alone
  over the saved machines, no Balancing. The draft
  showed both whenever more than one machine was
  listed; Balancing now joins only once the network is
  on (or its status not yet read).
- Tests: v1 parse semantics in `machines_rpc`
  (`background_sync_and_balance_prefs_match_v1_parse`),
  device-prefs load/persist round-trip in `settings`
  (`machines_device_prefs_round_trip`).

## Owed, honestly

- Consumers are federation work and still owed whole:
  the terminal-link gate Light feeds
  (`TerminalLinkGate`), the balancing pick for new
  threads (eligibility/load/last-used, composer draft
  naming), and the often-offline weight-row note (needs
  uptime data this client does not hold). The prefs now
  persist exactly as v1 so those consumers read real
  values when they land; nothing here pretends they run.
- Weight rows iterate `rest.machines`; v1 iterates
  `buildCards` (member-only cards included). Card-only
  members get no weight row until the federation card
  model lands.
- Still owed from docs/fed-r49.md: per-machine
  connections + merged lists, borrow opener UI,
  update-run phases/retry/persist, SSH-add environment
  dialog, ts_name tooltip, composer `watchOutbox`,
  second-machine device verification (zero).
- Not release-ready: unsigned, no device test.
