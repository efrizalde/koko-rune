# acct r52 — account sheet eye, folder Choose…, problem disclosure

Base `origin/main` 30853b7 (r51 merged). Judge: koko
`7d6028d` = pin, re-verified latest (`git ls-remote`
HEAD) at lane start; v1 read as text
(`dialogs/Account.tsx`, `kit/Problem.tsx` `useDetails`,
`usage/accounts.ts` `flashAccount`,
`settings/Accounts.tsx`).

## Audit of the owed list at 30853b7

- Account sheet Use-for-new-threads default switch
  (v1 Summary `offerDefault`): absent. Still owed —
  needs summary account resolution (isDefault/others)
  + `makeDefault` write; rune summary is queue-count
  based and the accounts pane paints seeded groups.
- Account flash (v1 `flashAccount`, 900ms highlight
  after local finish): absent. Still owed — no flash
  state or accounts-list highlight target yet.
- Problem detail disclosure (v1 `useDetails` on
  ErrorBody + PasteStep wrong code): absent, and
  `login.problem.detail` was not even parsed. Landed
  below.
- Folder Choose… picker (v1 PickStep, local only):
  field existed, no Choose button. Landed below.
- Code show/hide eye (v1 PasteStep secure field +
  `account-code-toggle`): `code_shown` was dead state
  and the field painted the code in plain text.
  Landed below.
- Accounts-pane Default switch / Projects Choose… /
  Compact idle threads: already wired
  (`account_make_default` / projects checklist dialog
  / `account_cycle_idle`, settings-doc patch).
  behaviors-left §2 listing them patch-only is stale.
- OMP Default profile select: already wired
  (`omp_profile_field` inherit/default/named + name
  save, project overrides). Also stale there.

## Landed

- Paste step: code field is secure-masked by default
  (Rune `El::secure`, mono), eye toggle
  (`account-code-toggle`, Show/Hide code,
  `a11y_selected`) flips `code_shown`; Enter submits
  (v1 `onSubmit`). No code value is logged or stored
  beyond the existing field.
- Pick step advanced folder: Choose… button beside
  the field when the folder is on this machine
  (not several-machine), native folder panel
  (`tx.open_folder`); pick fills the field, cancel
  keeps it, failure names itself on the notice pill.
- Problem disclosure: `parse_login` reads
  `problem.detail` (trimmed, blank = none);
  Show/Hide details toggle + mono detail box + Copy
  (v1 `useDetails` shape) on the error step and the
  wrong-code paste step. Copy settles on the notice
  pill (house pattern) instead of v1's 1.5s check
  icon — named deviation.

Seeded scenes unchanged (sheet closed in snaps), no
Δ8 claimed. Not release-ready: unsigned, no device
test.

Tests: problem-detail parse (trimmed, absent = none)
in the existing login test; targeted
`cargo test account_sheet` 3 passed. Gate: ohmyrust
audit --changed 0 errors, `cargo fmt --check` clean,
clippy `--all-targets -D warnings` clean (shared
target dir; first attempts hit disk quota under
12-lane load, then passed). Full suite not run.
