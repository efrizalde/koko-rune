# r90 pals onboarding starter-card keyboard (judge koko 4dcaca7 v0.5.8)

Base `941b6d4`. v1 read via `gh api` at `4dcaca7`:
`apps/gpuix/src/pals/Onboarding.tsx` starter card —
`role="button"`, `tabIndex={0}`,
`aria-selected={active}`, `onClick` picks, and
`onKeyDown` picks on `enter`/`space`.

## Gap

The port's `starter_card` (`src/pals_onboarding.rs`)
had role/label and press only: not focusable, no
selected state announced, no Enter/Space. A keyboard
user could not reach or pick a starter card at all.
This was the audit's onboarding "starter-card
Enter/Space" remainder, verified still open at base
(group member-row Enter/Space already landed).

## Fixed

- `.focusable(true)` (v1 `tabIndex={0}`) and
  `.a11y_selected(active)` (v1 `aria-selected`).
- `on_key`: Enter or Space picks via the same
  `pick_onboarding` press path; other keys fall
  through unconsumed, as v1.
- Test `starter_card_picks_on_enter_and_space`
  pins the key predicate (Enter/Space yes;
  Escape/Tab/text no).

## Verification

- `cargo fmt` clean. Local targeted test was
  SIGTERM-killed under lane contention before
  reporting; CI on the pushed branch is the
  test/clippy verdict.
- No parity number claimed; no seeded scene covers
  onboarding keyboard focus. Not release-ready:
  unsigned, no device test.

## Owed

- Onboarding glass paint, inline catalog anchoring,
  busy spinner, Skip/Back/custom wait mid-save,
  refusal copy (audit §2), untouched here.
