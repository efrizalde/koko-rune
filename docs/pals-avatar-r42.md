# Pals uploaded avatar decode + About version (r42 lane PALS B)

Base: `origin/main` `4f67de0`. v1 judge: koko
`6b5042c` v0.5.0. Sources read at 6b5042c:
`pals/PalAvatar.tsx`, `pals/store.ts`
(`avatarFile` / `usePalAvatarFile`).

## Audit (before)

Preset portraits and the banner/What'sNew host
both landed in r41 (`docs/palsport-r41.md`,
`docs/palsbanner-r41.md`); re-doing either would
be fake progress. The named remainders were:
uploaded-avatar bytes (`pals.avatar.get`) in every
avatar paint, and Settings > About's Koko row
painting the crate version (0.1.0). The update
surface proper / NetworkIntro / artwork radial
scrim stay owed (no `platform/update.ts` seam).

## Landed

- `Avatar::Image(revision)`: the fold keeps the
  upload revision (card, settings `avatar_for`,
  transfer summary), so paint and cache key on
  `pal_id:revision` exactly as v1.
- `src/pals_portraits.rs` uploaded cache (v1
  `avatarFiles`): claim-once per revision
  (decoded or in flight never re-reads), settle
  decodes base64 through Rune's `ImageCache`
  (5MB `PAL_AVATAR_MAX_BYTES` cap; garbage/oversize
  forgotten like a refusal), 200-entry cap evicting
  oldest, a refused read is forgotten so the next
  list fold retries (v1 deletes the failed entry).
- Fetch triggers: local `pals.list` fold, remote
  list fold (queued over the relay), and any
  single-Pal fold (`put` / `fold_detail`, so an
  `avatar.set` answer with its new revision reads
  its own bytes). `PalAction::AvatarGet` carries
  the requested revision as cache key only; the
  wire params stay `{pal_id}`.
- Paint: `avatar_core` paints decoded uploaded
  bytes first (cover-crop, radius, 1px rim — the
  shared image branch), else the built-in Riri
  fallback, else hue initial. Every surface on the
  shared core gets it: cards, groups, chat
  hero/chip, desk, detail, settings header/profile,
  transfer. Seeded scenes queue nothing (no list
  fold), so seeded paint is unchanged.
- Settings > About: Koko row paints
  `whats_new::APP_VERSION` (0.5.0), not the crate
  version.

## Still owed (exact)

- Picked-image preview bytes in create/settings
  pickers + drag-drop onto the preview (r41 owed,
  untouched here); Pals onboarding flow.
- Update surface proper (rail badge/announcement/
  details), NetworkIntro, artwork radial scrim +
  live 20vh height (r41 owed, untouched here).
- Cache is process-global keyed `pal_id:revision`
  like v1's module map; two computers serving the
  same pal id at the same revision would share an
  entry (v1 has the same shape).
- Parity % vs 6b5042c refs: no uploaded-avatar
  reference frame; no number claimed. Not
  release-ready: unsigned, no device test.

## Gate

Recorded in the lane report (fmt/clippy/test/
ohmyrust + CI).
