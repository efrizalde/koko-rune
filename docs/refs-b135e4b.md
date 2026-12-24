# v1 reference captures at `b135e4b` (v0.4.4)

Pin chase `93f0ef2` ->
`b135e4b84e31b5a1f0030b8368b61ef71d646384` (koko main
moved a third time this lane, verified 2026-12-24
~19:50 WIB; the queued 93f0ef2 captures were cancelled
before filing — no `reference-93f0ef2/` dirs).
Delta 6 commits, 38 files: PR #1721 onboarding
redesign (setup flow with Gargantua + Orbital Capture
scenes, own glyphs, release-artwork banners in dialogs,
`apps/gpuix/src/onboarding/*` mostly new, settings
About/sections, packaging scripts) and PR #1726 mobile
reconnect probe. No daemon/wire/seed/version change;
version stays 0.4.4. Onboarding seeded surface is
expected to change for real; every other surface
should match 9df1351 modulo clock noise. Previous mean
95.7057 vs 9df1351 refs is stale-pin once these land.
Branch stays `feat/refs-9df1351`, cache key
`refs-addon-b135e4b-v1`.

Port owed (bigger slices, not pin lane): onboarding
redesign 1:1 (Gargantua/Orbital Capture scenes, flow,
glyphs), dialog release-artwork banners, Read-image
preview + reconnect fixes from 93f0ef2, plus the
9df1351 list in `docs/v1-9df1351-delta.md`.
