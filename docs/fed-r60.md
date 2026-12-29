# fed r60 — shared sign-ins lender choice (borrow opener)

Base `origin/main` `b0cec00`. Judge/pin: koko main
`52d4680`, read as text via `gh api`:
`accounts/offers.ts`, `accounts/OfferCard.tsx`,
`accounts/queue.ts`, `accounts/actions.ts`,
`accounts/adapter.ts`, `accounts/store.ts`,
`settings/Accounts.tsx`.

## Audit of the owed list at b0cec00

- behaviors-r49 §1 "borrow opener owed:
  `open_account_queue` is engine-tested dead code, no
  UI opener; Add account never borrows" is stale in
  its first half: r51 landed the setup-offer opener
  (Accounts pane "Use your accounts on {machine}?" +
  "Set up" → `open_account_queue`, borrow first;
  docs/acct-r51.md). Verified in tree at lane start.
- "Add account never borrows" matches v1: `planAdd`
  (queue.ts at 52d4680) is one `sign_in` per ticked
  machine, never borrow. Not a gap; no fake opener
  added there.
- The real unreachable leg: borrow items only plan
  where a machine already reports a `lending`
  account, and nothing in koko-rune could turn
  lending on. v1's entry point for that is Settings
  › Accounts "Shared sign-ins" (`SharedSignIns`):
  choose which machine lends, per lendable agent
  (Codex/omp, never Claude) on per-kind daemons
  (`login.broker.per_kind.v1`), else one choice for
  every agent; gated on ≥2 machines + local
  `login.broker.v1`. That is this lane.

## v1 flow recorded (52d4680)

- Read: `login.broker.status {}` when many machines
  and local feature `login.broker.v1` (store.ts);
  a failed read keeps the last good sharing (#786).
  `sharingFrom` (broker + `lender.usable_for_new`/
  `reason` verdict), `lendersByKind`
  (`lenders_by_kind`, missing kind = no lender),
  `lenderOptions` (`lenders`, supported or current
  lender, `can_share || is_lender`).
  `lenderUsable`: daemon verdict, else
  `online_ratio_7d >= 0.9` (`ALWAYS_ON_RATIO`).
- Write: `login.broker.set {machine_id,
  sign_out_old: false, provider?}` (`setSharing`);
  clearing one agent while a network-wide lender
  exists pins every other agent to its current
  lender, clears the default, then clears the agent.
- Copy: "Shared sign-ins"; "A machine without its
  own sign-in uses the one you choose." (+ Claude
  sentence when Claude is used); options "Each
  machine signs in" / "From {name}"; stop confirm
  "Stop sharing {agent} sign-ins?" / "Stop sharing
  {machine}'s sign-ins?" + "Machines that use them
  ask you to sign in when their current sign-in
  ends."; settle toasts "Your machines use {name}'s
  {agent} sign-ins" / "Each machine signs in to
  {agent} itself" / "Your machines can use {name}'s
  sign-ins" / "{name} stopped sharing its sign-ins";
  refusal is a named problem, never faked success.
- Offer kinds at pin: `OFFER_KINDS` grew to include
  `grok-build` and `muse`; rune still listed four.

## Landed

- `machines_rpc`: `online_ratio_7d` parsed from
  `network.status` members (through `rest::Machine`
  into `SheetMachine`), `lender_usable`,
  `parse_broker_status` (`Sharing`/`LenderOption`/
  `BrokerStatus::lender_of`) porting the adapter
  rules above.
- `features`: Accounts entry (`read_account_offers`)
  also reads `login.broker.status` under v1's gate;
  failed read keeps last good. `share_sign_ins`
  queues `login.broker.set` legs (pinning dance
  included), busy refuses a second choice; settle
  announces v1's words and re-reads accounts+status;
  refusal paints "Couldn't {action}. {reason}" on
  the section, drops later legs, re-reads status.
  `OFFER_KINDS` now matches pin (grok-build, muse).
- Settings › Accounts: live-only "Shared sign-ins"
  section under the setup offers, v1 copy, per-kind
  rows only for agents someone has, current choice
  and unshareable candidates disabled, lender
  warning reason painted, stop-sharing confirm
  inline. Seeded pane unchanged (single machine).

Deviations, named: choice buttons stand in for v1's
Select popover; stop confirm is inline, not v1's
ConfirmDialog; candidate fallback (daemon sends no
`lenders`) is online machines without the
sharing-feature filter (remote features unread
here) — the daemon's refusal names itself. Offer
answers (Not now/Never), always-on and
terminal-login offer cards, daemon-computed
`accounts.offers`, the opening OfferCard, and
per-account machine-chip sign-in (`signInWith`)
stay owed. Borrow planning still accepts any
machine reporting `lending`, not only the chosen
sharing machine. Multi-machine verification: zero
(no second machine). Not release-ready: unsigned,
no device test.

Tests: `broker_status_parses_sharing_lenders_options`
(verdict/reason, per-kind, options filter,
ratio fallback, unreadable = nobody, ratio parse)
and `share_sign_ins_legs_and_refusal` (set params,
busy guard, settle words, pinning legs order,
refusal drops legs + re-read, failed status keeps
last good), plus existing `account_offers` test.
Local targeted run started but was killed under
12-lane memory saturation (239MB available) before
finishing; ohmyrust audit --changed 0 errors,
`cargo fmt` applied. CI is the gate.
