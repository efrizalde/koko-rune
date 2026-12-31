# accounts r66 — saved defaults without re-probing CLIs (#2442)

Base `d537b01` (r65 merged), branch `feat/r66-accounts`.
Judge: koko `44e1640` (v0.5.7), audit `docs/refs-44e1640.md`.
v1 read as text: `usage/accounts.ts`
(`withDefaultAccounts` / `applyLocalDefaults` /
`defaultsEpoch` / `knownProviders`), `accounts/actions.ts`
(`makeDefault`), `accounts/store.ts` (`adoptSettings`,
`applyRemoteDefaults`, `settings.changed` watch),
`accounts/defaultSwitch.test.ts`.

## Landed

- `features::with_default_accounts`: projects saved
  `providers[kind].default_account` onto cached rows —
  absent/null/empty reads as the `default` instance, a
  missing provider defaults its `default` row, ACP
  instances never become default this way. Returns
  whether any row changed (v1's original-reference
  signal, in Rust form).
- `Features::apply_local_defaults(doc)`: bumps
  `defaults_epoch`, remembers `known_providers`, and
  projects onto every cached local list at once —
  composer accounts, usage-card limit summaries,
  account-machine rows (local only), and the account
  sheet (local machine rows + local target list).
  Queues no `providers.accounts.list` re-probe.
- Applied where v1 applies it: every adopted settings
  document (`Event::SettingsDoc` — initial load,
  `settings.changed` re-read, saved `settings.update`
  answer; v1 `adoptSettings`) and the pricing-save
  document adoption in `main.rs`. The Settings ›
  Accounts default switch also projects its locally
  edited document at once, before the daemon answers
  (pending highlight).
- Stale-read guard (v1 `defaultsEpoch`): `Call::Limits`
  and `Call::AccountList` carry `at_defaults`, stamped
  at queue time (`queue_account_list` is now the only
  account-list queue path). A local read queued before
  a default was saved re-projects `known_providers`
  when it lands, so it cannot revert the new default
  in composer accounts, machine/sheet rows, or card
  summaries. Remote account reads are untouched —
  remote machines keep their own defaults.
- Test `saved_defaults_project_without_reprobe`
  mirrors v1 `defaultSwitch.test.ts`: Antigravity
  `default` ↔ `sbj` by saved `default_account`,
  null/omitted back to `default`, unchanged projection
  reports no change, missing-provider/ACP cases, no
  re-probe queued by `apply_local_defaults`, and a
  stale in-flight read keeping the saved default.

## Honest gaps

- Remote defaults (v1 `applyRemoteDefaults` + the
  per-machine epoch guard in `readMachine`) are not
  ported: Rune has no remote make-default write yet
  (only the local terminal-login switch in Settings ›
  Accounts), so there is no remote saved document to
  project. When remote make-default lands, it needs
  the same epoch guard per machine.
- Shared defaults (`accounts_shared.defaults`, v1
  `makeDefault` shared leg + `settings.changed`
  re-reading the account list to learn which shared
  defaults this machine follows): not ported. A shared
  default changed elsewhere still needs an account
  list re-read to take effect here; the local
  `default_account` projection above is the
  non-shared leg only.
- Named-account make-default from the accounts
  surfaces (v1 `makeDefault` for a named/keyless
  account, e.g. Antigravity `sbj`) still has no Rune
  write path; this slice makes a saved
  `default_account` apply everywhere cached without a
  probe, it does not add the picker action.
- The Settings switch projects before the save is
  confirmed; if `settings.update` is refused, the
  projection stands until the next settings document
  or account read (pre-existing local-state behaviour
  on save failure, not new here).
- `with_default_accounts` treats a row with no
  instance as the `default` instance; v1 compares the
  instance string exactly (its rows always carry one).
  Daemon rows carry an instance, so this only affects
  legacy/summary rows without one.
- No visual change: `is_default` already painted
  (default badges, composer account, card titles);
  this slice only changes when the flag moves. No
  snap re-measure owed for this lane.
