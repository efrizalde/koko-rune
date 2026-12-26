# Pals banner / What's new (r41 lane PALS BANNER)

Base: `origin/main` `ef3c807`. v1 judge: koko
`6b5042c` v0.5.0 (latest main re-verified at lane
start). Sources read at 6b5042c:
`platform/WhatsNew.tsx`, `platform/whatsNew.ts` +
test, `platform/releaseHistory.ts` + `.json`,
`platform/UpdateSurface.tsx` (`ReleaseArtwork` /
`ArtworkClose`), `platform/prefs.ts`,
`shell/platform.ts` (`compareVersions`).

## Audit (before)

The banner host was owed since onboarding-r38 /
onbset-r40 ("Banner/What'sNew host: needs
release-history data, update state and the
once-per-version gate"). The Gargantua banner
artwork (`banner_el`) was ported but dead-code. For
0.5.0 this dialog is the Pals announcement surface:
"Koko Pals arrive across daemon, protocol, desktop,
and mobile…".

## Landed

- `src/whats_new.rs`: bundled release history
  (`assets/release-history.json`, v1's
  `releaseHistory.json` verbatim, 46 entries,
  0.5.0 first), `compare_versions` (semver
  precedence incl. prerelease numeric/alphanumeric
  rules), `entry_for`, `format_release_date`,
  eyebrow copy, and the launch decision ported from
  `decideWhatsNew` with v1's test cases: first
  install records silently, pre-feature install
  counts as upgrade, same/downgrade quiet (marker
  never lowered), dev build shows last stable notes
  claimed against the dev version, later dev does
  not repeat, stable after dev still shows, no
  bundled notes records, unreadable prefs /
  unparseable version never show.
- Gate wiring: `record_first_install` in setup
  before connecting (a device ID created during
  startup cannot turn a fresh install into an
  upgrade); decision armed for 1200ms after the
  shell is up, held while onboarding is up, run
  once; seen version claimed on open in
  `device-prefs.json` (`koko.whatsNew.seenVersion`,
  sibling keys preserved, temp+rename); a claim
  that cannot be kept suppresses the dialog;
  `KOKO_WHATS_NEW=force` shows newest notes without
  claiming. Running version is `APP_VERSION`
  0.5.0, bumped with the pin.
- Dialog (v1 `WhatsNewDialog`): 576 wide, radius
  24, Gargantua banner artwork card (inset 12,
  height 164 at the seeded window, logo over,
  breathing clock while open), round artwork close,
  eyebrow `What's new · v0.5.0 · Dec 26, 2026`,
  title `Koko 0.5.0 is here`, scrolling notes
  (summary paragraphs + 81 link rows opening via
  the existing open-url seam), footer Release
  history (dismisses, opens Settings > About) /
  Done. Escape and scrim press dismiss.
- Settings > About: Release history section (v1
  `ReleaseHistorySection`) — every bundled release
  newest first, Current mark on 0.5.0, date,
  chevron, notes expand on demand.
- Seeded scenes `whats-new` / `whats-new-dark`
  (+ CI snaps), eye-checked.

## Still owed (exact)

- Update surface proper: rail update badge/card,
  once-per-version announcement card, release
  details dialog (`platform/update.ts` state —
  checking/downloading/installing — has no rune
  seam yet); NetworkIntro banner host.
- Artwork radial scrim behind the logo (banner +
  logo paint; scrim SVG does not); artwork height
  is fixed at the seeded-window clamp, not live
  20vh; dialog max-height/scroll cap is a fixed
  380 notes cap, not window-height-derived.
- About "Koko" row still paints the crate version
  (0.1.0), not `APP_VERSION` — pre-existing, left
  for the deliver lane to reconcile.
- Parity % vs 6b5042c refs: no What's new reference
  frame captured; seeded scenes eye-checked only,
  no number claimed. Not release-ready: unsigned,
  no device test.

## Gate

CI linux green at `195b646` (run 51953550876: fmt
`--check`, clippy `--workspace --all-targets
-D warnings`, full `cargo test --workspace` incl. 3
new tests — decision cases, semver precedence,
bundled history/eyebrow/date — and snap capture);
local clippy `-D warnings` clean too. Seeded
`whats-new{,-dark}` snaps eye-checked from the CI
artifact: banner artwork + logo, eyebrow/title,
Pals summary, link rows, footer, both themes.
Windows job still in progress at record time.
