# Settings storage/about r29 (vs koko `04b022b`)

Base `e694663`, branch `feat/storage-r29`.

## Became real

- Storage sizes: entering the Storage tab queues
  `storage.stats {}` (v1 `useResource('storage.stats')`);
  Database / Images and files paint `formatBytes` sizes,
  Terminal history row appears when
  `terminal_scrollback_bytes > 0`, media-rewrite meter +
  "Moving images out of the database · n of m" while
  `media_rewrite.done` is false. Refused read with no
  sizes held paints v1's error line; held sizes stay.
- Reclaim row: v1 `reclaimView` ported exactly
  (`src/storage_rpc.rs`): loading / idle (free-about
  line + Reclaim space button) / moving (disabled) /
  reclaiming (meter + written-of-total) / done (Freed
  line) / low-disk / nothing / failed (red line + Try
  again). Press queues `storage.reclaim {}` with v1's
  no-client/already-starting guard; settle merges the
  returned status and refreshes stats (v1 `finally`);
  refusal paints failed (v1 catch).
- About versions: Koko row paints this build's
  `CARGO_PKG_VERSION` (was stale hardcoded `0.3.2`);
  Daemon row and Agents > Updates kokod row paint
  `daemon.info.version` ("…" until info lands).
  `daemon::Event::Info` now carries
  version/protocol/os/arch/data_dir from the connect
  probe; About adds Protocol/Host/Data rows once info
  lands (v1 About.tsx), seeded scenes unchanged.
- Hardcoded live claims: with a daemon document held
  (live), GitHub/Linear, skills Synced, Marketplaces
  "2 sources" paint "…" and Driver paints "Checking…"
  (v1 loading paint) instead of invented status;
  Terminal command paints "Not available in this
  build." (no cli-status seam here). Seeded scenes keep
  the v1 reference seed paint. Allowed apps reads the
  real `computer.always_allowed_apps` count from the
  settings document.

## Left

- `storage.reclaim.progress` notifications not
  subscribed: a running reclaim updates on stats
  refresh (tab re-entry / reclaim settle), not live.
  Media-rewrite 4s poll (v1) also not wired.
- Factory reset section (v1 `FactoryReset.tsx`,
  gated by `canFactoryReset`) not ported.
- Integrations (`integrations.list`), skills sync,
  marketplaces, computer driver (`computer.status`)
  panes remain unported reads — honest unknown live,
  listed here rather than faked.
- CLI status/install (v1 `platform/cli.ts`) not
  ported; About update check / release history rows
  still owed.
- Stepped-bytes animation and done check glyph are
  plain text here.
