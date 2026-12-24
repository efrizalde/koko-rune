# Owed multi-machine account + embedded login terminal

Lane `feat/owed-multi-machine-account`, 2026-12-24.
v1 judge re-verified at lane start: `efrizalde/koko`
main `49fe0143281d34c0b9e910aac54c499b6442cd5e`
(v0.4.3). Behaviour recorded from v1 `Account.tsx`,
`useAccountLogin.ts`, and the accounts queue/actions/
offers modules at that pin.

## Landed

- Pick step machine checks when several machines are
  live: checkbox rows (local first, paused members
  excluded as in v1's unified others), blockers
  `Offline` / `Update needed` / `Not installed`
  (provider availability and the Antigravity feature
  read from that machine), `Update` button on
  update-needed rows, Continue requires a target.
  Folder only rides a single-machine add; Antigravity
  adds are always named accounts, never the computer's
  own `agy` login unless explicitly own-login.
- Queue: one sign-in per ticked machine, sequential,
  progress chips, Cancel + Skip, per-item results
  (`signed_in` / `already` / `borrowed` / `skipped` /
  `failed`), summary counts + per-machine rows, all
  skipped closes with no summary. First settled
  email/name/colour carry to later machines.
- Login modes per v1 `loginModeFor`: own login
  terminal, Antigravity paste, remote+handoff
  browser, remote Claude paste, remote Codex device
  code, Cursor browser, local browser kinds browser.
- Update step: a remote machine without
  `accounts.write.v1` (and neither write scope) shows
  `Update Koko on {machine}` before any sign-in;
  `daemon_update.run` outcome lines match v1
  `updateLine`. This computer is never asked to
  update for its own sign-in.
- Authorize-only handoff (Claude Code/Codex, both
  daemons carrying `accounts.login.handoff.v1`):
  remote browser login is not auto-opened here,
  Authorize enables when the login reports `handoff`,
  local `providers.accounts.login.handoff` returns
  the page to open here, open-again + code fallback,
  ask failure and the 4s no-handoff stall fall back
  to a code, release via `handoff.cancel` on
  restart/close/advance/code switch.
- Borrow engine (v1 `borrow`): reuse named /
  same-email / unfinished / already-borrowing /
  leftover managed account, create only when none,
  `login.broker.bind`, discard created account on
  failure/cancel (remembered unfinished while
  unreachable), problem title/body + sign-in-here
  label, sign-in-instead discards and starts a real
  sign-in, and a borrowing account stops borrowing
  (`broker_account: null`) before signing in itself,
  refusal named. Lendable kinds are Codex/omp, never
  Claude Code (`lender_for`).
- Embedded login terminal: terminal-mode and legacy
  sign-ins paint the actual PTY in the sheet
  (256px box, styled runs + cursor, subscribe with
  replay, resize 53x12, raw keys + paste chord,
  root chords yield while focused), routed to the
  machine the terminal runs on. Legacy daemons:
  `providers.accounts.sign_in` terminal, exit settles
  the item, update copy shown.
- Remote titles/copy name the machine (paste/device/
  duplicate/someone-else/error/lost/terminal).
- Finish values: settled/typed name, else email,
  else suggested; item colour, else suggested when
  free, else next free; first usable account becomes
  default unless a shared default exists (shared
  defaults read from local `settings.get`).

## Transport (named deviation)

True v1 multi-machine is a federation hub (per-machine
clients, routes, identity proof, saved device tokens,
merged lists). That remains owed for threads/projects/
tasks. This lane implements the narrow account-lane
transport in the daemon client:

- Grant minted through the local daemon:
  `network.client_grant {machine_id, device_id:
  "koko-rune-desktop"}` — a distinct device id, so
  v1's own token is never revoked. Tokens are used
  once at the relay upgrade, never logged or
  persisted; a fresh grant is minted per reconnect.
- Relay route through the local daemon:
  `{local_base}/relay/{machine_id}/ws` with
  `Authorization: Bearer <grant>` and
  `X-Koko-Relay-Auth: Bearer <local token>`.
- After connecting, `daemon.info` must name the
  target machine (`machine_id`/`environment_id`)
  before any account call rides the socket; a
  mismatch drops the connection unsent.
- Deviation: v1 also proves a signed well-known
  identity before sending a credential on direct
  routes. The relay route is reached only through
  the trusted local daemon with a grant minted for
  that machine; no direct-route dialling is done.
- Remote failure settles the call named
  (`could not reach {machine}: …`) and drops only
  that relay socket; the local session stands.
  Mutations are never silently retried.
- Remote notifications forwarded:
  `providers.accounts.login.changed`,
  `terminal.output` / `terminal.exited` /
  activity-exited.

## Still owed

- Unified accounts / offers surface that creates
  borrow/setup queue items in normal UI. The queue
  engine, borrow planning (`lender_for`) and
  `open_account_queue` landed and are unit-tested;
  Add account itself never borrows, matching v1
  `planAdd`. No fake opener was added.
- Full federation: per-machine daemon connections
  and merged threads/projects/tasks lists.
- Success "Use for new {agent} threads" default
  switch on the summary, account flash, problem
  detail disclosure, folder picker, code show/hide
  eye (carried from round11).
- Real second-machine device verification: zero.
  Builds remain unsigned; not release-ready.

## Verification

- Unit: plan/blockers/modes/lender/update lines,
  multi-machine queue + handoff + summary, handoff
  stall fallback, update step + skip-all, borrow
  create/bind/failure/sign-in-instead and named-bind
  advance, embedded terminal subscribe/output/key/
  paste, legacy exit advance.
- Fake-daemon relay test: grant params, relay route
  + both credential headers, identity check, remote
  account list, remote terminal subscribe with
  forwarded output/login notifications, refused
  grant settles named and the local session stands.
- Seeded scenes: sheet closed and machines not live,
  single-local by construction; no Δ8 claimed for
  the account sheet (no v1 ref snap for it).
