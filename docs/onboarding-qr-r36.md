# Onboarding QR r36 — live Connect pairing code

Lane `feat/theme-r36` off origin/main `176bad9`. Judge:
koko v1 `3a8730e` (pin) `onboarding/ConnectScene.tsx`;
the same QR effect is unchanged at latest main
`6b5042c` (pin chase in a parallel lane).

## Audit (owed candidates, behaviors §10)

Image backdrops, window material, PNG palette
extraction, and the Gargantua banner are already landed
past the 2026-12-24 audit. Still owed from §10:
Connect scene live QR/invite (placeholder), export /
fork / crash dialog kinds, WhatsNew host, reduced-motion
query. Picked: **onboarding Connect QR** — disjoint from
the other r36 lanes (composer/dock/machines/palette/
tasks/terminal) and wired to real daemon calls, not
intent-only paint.

## Ported 1:1

- Entry: arriving at Connect (scene 4, any route —
  footer, stepper, Cmd+Enter) queues
  `access.exposure.get` + `access.pairing.create
  {role: "operator", expires_in_secs: 600}` exactly as
  v1 sends (no `allow_elevated`), once per flow; seeded
  scenes hold no client and queue nothing, so seeded
  snaps are unchanged. Flow restart re-arms (v1 remount).
- Settle: address via the existing `suggested_address`
  (exposure settles first, queue order); empty or
  loopback address, missing environment id, or a refused
  create paints v1's placeholder ("Open Pairing options
  below to generate a code.") — v1 swallows the failure.
- Paint: 144 white tile with the QR (`qr_tile`, shared
  with the pair dialog), 18px spinner while busy,
  placeholder otherwise; "Open Koko Mobile › Scan
  pairing code" + encryption caption unchanged.
- Copy link button appears beside Pairing options once
  a link settles (v1 secondary/ghost pair): copies the
  `koko://pair?…` invitation, notice pill reads
  "Pairing link copied." (this client's toast surface).

## Leftovers

- Export / fork-turn / fork / move / report / crash /
  goal / worktree-cleanup dialog kinds, WhatsNew host.
- Image backdrop layer (dominant tint still paints),
  window-material opacity/blur model, OS reduced-motion.
- Connect layout at `6b5042c` (Pals redesign) not
  chased here; QR behaviour is identical there.

Not release-ready: unsigned, no device test.
