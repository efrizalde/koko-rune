# acct r51 — borrow opener + SSH-add dialog

Base `origin/main` 82dbaa8 (r50 merge). Judge: koko
`7d6028d` = pin (re-verified latest at lane start;
`gh api` then rate-limited, so v1 was read as text
from the local checkout for `accounts/offers.ts`,
`accounts/queue.ts` `planSetup`/`lenderFor`,
`environments/Dialogs.tsx` `SshForm`,
`environments/ssh.ts` `explain`, `shell/platform.ts`
`parseSshTarget`/`sshConfigHosts`, and
`settings/Machines.tsx` add-over-SSH row).

## Audit of the owed list at 82dbaa8

- Borrow opener owed: `open_account_queue` and
  `lender_for` were engine-tested dead code; no UI
  created borrow/setup items. True.
- SSH-add environment dialog absent. True.
- Clipboard-auto: already landed r41
  (`clipboard.status` read on pane entry,
  `network.allow.set` toggle, switch flips on
  settle; docs/machines-rpc.md). behaviors-r49
  listing it owed is stale.
- Stolen-remove: already landed r45
  (`Dialog::RemoveMachine`, stolen checkbox +
  `also_remove` member-order list, error inside the
  dialog; docs/fed-r45.md). Also stale in
  behaviors-r49. Both re-verified by their existing
  tests in this lane's targeted run; not redone.

## Landed

- Setup offers (v1 `new_machine` offer leg,
  client-computed fallback): Accounts tab entry
  reads every online unpaused machine's accounts
  (`providers.accounts.list`, remote via the relay
  transport); settles fill `account_machines` (and
  survive the poll sync's rename/online re-sync).
  `account_offers` offers, per target machine, the
  accounts signed in elsewhere and missing there —
  unknown is never missing (both lists must have
  landed, target unpaused, agent not reported
  uninstalled), borrow where a `lending` machine
  can lend that email (v1 `lenderFor`, Codex/omp
  only, never Claude), else sign-in; borrows first
  (v1 `planSetup`). Live-only "Set up on your
  machines" section on the Accounts pane, v1 card
  title "Use your accounts on {machine}?" + "Set
  up" accept running `open_account_queue` — the
  dead-code expects on it and `lender_for` are
  gone. Seeded pane unchanged.
- SSH-add dialog (v1 `SshForm`): "Add over SSH"
  button beside Add a machine (live network-on
  row), dialog with Name / Machine (`user@host`) /
  hint / Advanced data directory, `~/.ssh/config`
  host suggestions (v1 `sshConfigHosts`, prefix
  filter, max 4), name 1–80 + target parsed
  rule-for-rule (v1 `parseSshTarget`: `ssh://`,
  bracketed IPv6, `host:port`, charset). Submit
  runs the real connect step: key-only ssh probe
  (`BatchMode=yes`, `StrictHostKeyChecking=
  accept-new`, `ConnectTimeout=15`, v1 arguments)
  on a thread, busy refuses close, settle folds in
  tick; failure paints v1 `explain` words inside
  the dialog.

Deviations: daemon-computed offers
(`accounts.offers`), offer answers (Not now/Never
in shared prefs), always-on and terminal-login
offers, and the sharing-machine choice
(`login.broker.status`) stay owed — the lender
here is whichever machine reports a `lending`
account. SSH install/start/pair bootstrap legs
(kokod install over SSH, tunnel keeper, pairing)
stay owed; a passed connect step says so in the
dialog and points at add-by-code, never fakes
"Added". Address/invitation tab of the v1
environment dialog not ported (add-by-code dialog
already exists). Second-machine verification:
zero. Not release-ready: unsigned, no device
test.

Tests: offers (borrow-first, lender identity,
Claude signs in, unread never offers, already
signed-in excluded), ssh target/hosts/explain
(v1 cases), ssh dialog validation + busy-close
guard + settle fold; existing clipboard-auto and
stolen-remove tests in the same targeted run.

Gate: ohmyrust audit --changed 0 errors,
`cargo fmt --check` clean, clippy `--all-targets
-D warnings` clean, targeted tests 5 passed
(offers, ssh parse/hosts/explain, ssh dialog,
clipboard-auto, stolen-remove). Full suite not
run (12-lane load; first compile 13m33s).
