# Round 56 onboarding/dialogs/usage/toasts: plan value

Lane `feat/dialogs-r56` off `origin/main` `bf2682a`
(r55 merged). Judge: koko `a29d4c6` v0.5.2, v1 read
as text via `gh api`, not run.

## Audit (onboarding/dialogs/usage/toasts)

- Onboarding: probes/install-sign-in/QR/import polling
  still owed whole; daemon seams, not one bounded lane.
- Dialogs: fork/move/provision/goal/folders absent
  (federation-sized); export streaming/problem-row owed.
- Toasts: stack + delivery + OS posts landed; motion/
  hover-pause/collapsed-stack/action buttons owed
  (surface-wide, every caller).
- Usage: chart + provider filter, Active hours,
  Profile tiles/calendar landed; **plan-value section
  absent whole** (`usage/planValue.ts` + `PlanValue`
  in UsagePage) and rail rings ignored the untracked
  fold. Biggest bounded complete remainder: pure
  logic with a v1 test file, one section, local prefs.

Picked slice: **Subscription value end to end** +
rail untracked fold.

## Landed

- `planValue.ts` port in `src/features.rs`:
  `clean_plan_prices`, `migrate_legacy_plan`,
  `plan_period_cost` (24h = 1 day, 7/30, all-time
  none), `plan_value_multiple`,
  `plan_combined_multiple` (unpriced agents stay
  out), `plan_multiple_label`. v1's known-price table
  is empty on purpose (no evidenced list price), so
  the only price is the hand-set one; the reported
  plan name still paints beside the agent.
- Section (v1 `PlanValue`, after Profile/Active
  hours, gated rows + no provider filter + total cost
  known): "Subscription value" card, 42px combined
  multiple, v1 caption words (counting-only clause,
  pick-a-period, add-a-cost), per-agent rows (mark,
  name, plan, multiple, cost) with Set plan cost /
  `$price/mo` edit (digits+dot field, placeholder
  200, Save + Enter, Escape cancels, blank clears).
  Agents are the provider breakdown recombined from
  the profile model rows for the same period (turns
  only; none falls back to All agents at total).
- Persistence in `usage-prefs.json` under v1 key
  spellings `plan-costs` / `plan-cost`, beside
  fill/tab; save failure names itself in v1 words and
  keeps the edit open. Legacy single cost migrates
  once when agents land (one agent takes it and is
  named, several/zero stays unassigned with v1
  assign buttons); cleared from its old key either
  way, never counted twice.
- Rail rings now fold untracked providers out
  (`groups_excluding`, v1 railEntries).
- Seeded `usage-profile{,-dark}` scenes seed hand-set
  plan costs so the section paints its multiple; no
  v1 ref frame, no parity number claimed.

## Deviations / still owed (honest)

- Agents wait for the profile model breakdown; v1
  reads its providers summary directly. Same period,
  same split, one beat later on a cold page.
- No read-from-account price: v1's table is empty,
  so nothing paints differently; a future evidenced
  table lands as data, not UI.
- Draft filters digits/dot on save, not live per keystroke
  (v1 onChange strips); saved value identical.
- Rail hover UsageCard, toast motion/hover-pause/
  actions, fork/move, export streaming, onboarding
  probes/import: audit above.
- Not release-ready: unsigned, no Grope device test.
