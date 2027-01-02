# r93 pals onboarding busy spinner (judge koko 4dcaca7 v0.5.8)

Base `7a05503`. v1 read via `gh api` at `4dcaca7`:
`apps/gpuix/src/pals/Onboarding.tsx` Finish —
`<Button variant="primary" busy={busy}
testId="onboarding-finish">`; `kit/Button.tsx`
(`busy` keeps the label, leads it with a 12px
`Spinner`, and is disabled — `off = disabled ||
busy`, disabled fill/label, `aria-disabled`);
`kit/Spinner.tsx` (accent ring, `role="status"`,
label `Loading` by default).

## Gap

The port's Finish (`src/pals_onboarding.rs`) was
the shared `button()` with `enabled = !busy`: the
disabled paint with no spinner — a dim stand-in
for v1's busy state (the audit's onboarding
"busy spinner" remainder, verified still open at
base; r92 closed refusal copy, r90 starter keys).

## Fixed

- Busy Finish now paints v1's shape: label kept
  ("Finish & meet {name}"), 12px spinner leading
  it in the accent, disabled fill/label, no press
  handler, spinner as `status`/`Loading`.
- At rest it is the unchanged shared primary
  button; the press path is the same
  `submit_onboarding`.
- Test `finish_busy_leads_with_spinner_and_never_reacts`
  pins the paint decision both ways.
- The shared spinner glyph does not turn here:
  its angle is driven by the connecting poll
  (group-chat older-button precedent). Noted, not
  hidden.

## Verification

- Recorded after push (fmt + targeted test / CI).
- No parity number claimed; no seeded scene covers
  a mid-save onboarding. Not release-ready:
  unsigned, no device test.

## Owed

- Onboarding glass paint, inline catalog
  anchoring, Skip/Back/custom/connect staying
  live mid-save as in v1 (needs settle-after-close
  so the Pal still opens), spinner rotation.
