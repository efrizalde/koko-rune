# Round11 owed: account sheet + provider marks

Lane `feat/owed-account-marks-r11`, 2026-12-24. v1 pin
re-verified at lane start: koko main still `49fe014`
(0.4.3, `gh api`), so no refs/kokod bump owed.
Behaviour ported from v1 source at that pin
(`dialogs/Account.tsx` + `useAccountLogin.ts`,
`dialogs/accountPicker.ts`, `shared/lib/accounts.ts`,
`usage/AccountMark.tsx`, `ui.tsx` ProviderMark,
`providerMarks.ts`, `problems/actions.ts` `sign_in`,
`usage/UsagePage.tsx`).

Context menu + synchronized-output hold from the same
round11 owed list already landed in
`feat/owed-staging-r11` (docs/owed-staging-r11.md:
terminal right-click menu, DECSET 2026 hold + guard);
this lane closes the two items that lane named owed:
provider marks and the account sheet.

## Provider marks

- One registry: settings' real brand paths (Claude
  #D97757, Codex, Cursor, Grok, pi; OpenCode frame,
  Oh My Pi pi, Antigravity arc-A raster approximations)
  now export as `settings::provider_mark`, bot fallback
  for a kind with no mark (v1 `ProviderMark`).
- Painted where v1 paints them on usage surfaces:
  limit-card header 20px with the account colour dot
  beside it at the top-right (`AccountMarkStack`; CLI
  and unknown colours paint no dot, colour parsed from
  `providers.accounts.list` summaries), limits group
  header 14px, tracked-providers menu 16px, forecast
  provider head 14px, quota-source provider chips
  14px, usage breakdown provider rows 14px, account
  sheet tiles 18px and avatar tile 32px
  (`AccountAvatar`: colour tint/edge, CLI plain).
- Account colours are v1 `ACCOUNT_RGB` light/dark;
  palette order + next-free cycling ported.

## Account sheet (single machine)

- Openers: Settings > Accounts "Add account" (pick
  step), signed-out accounts pane "Sign in" (the
  agent's own login, v1 ownLogin), usage limit card
  "Sign in" (instance signs in again; no instance adds
  an account of that kind; Antigravity `default` keeps
  v1's Settings > Accounts fallback).
- Pick step: sign-in kinds only (Claude Code, Codex,
  Cursor, Antigravity — omp/OpenCode/pi have no Koko
  sign-in), 131px tiles with marks, Not installed goes
  to Settings > Agents (v1), name field (120 cap,
  blank = same as email; Antigravity has none),
  Advanced existing-folder field. Continue in browser
  where the kind supports it.
- Sign-in runs `providers.accounts.login.start`
  (browser local; Antigravity terminal + `named` for a
  new account; instance named explicitly for reauth /
  own login; folder as `directory`), followed by the
  `providers.accounts.login.changed` notification plus
  a 1s `login.get` poll, whichever first; stale polls
  never pull a login back (`acceptLoginUpdate`).
  Browser page opens once on this machine
  (`Tx::open_url_then`), Open browser again / Paste
  code instead / Use a code instead / Show terminal
  switch modes by cancel + restart, replaced cancels
  stay silent.
- Paste step: open-page + copy-link, code field,
  wrong code clears the field, names the refusal and
  restarts the attempt in paste mode; a code that
  never reached the daemon is `unsent`, never "wrong".
  The code is debug-redacted in the call.
- Device step: user code big, copy code, open page,
  15-minute expiry line. Terminal step: v1 copy per
  kind; the login terminal itself is not embedded yet
  (named below), the daemon runs it and the sheet
  follows the result.
- Lost sign-ins never wait forever: answered poll
  error = ended, 10s silence = offline, Try again
  picks the sign-in up if the machine still has it,
  else restarts. Canceled-by-nobody reads as the v1
  failure line with retry, never silent idle.
- Signed in: duplicate reports itself (already added /
  already signed in), someone-else asks Keep / Try
  again (Keep saves name/colour, never default), a
  new account saves via `login.finish` (typed name,
  else email, else suggested; suggested colour when
  free else next free; first usable account of the
  kind becomes default), own/reauth finishes at once.
  Success summary names the email; limits re-read.
  Closing cancels a running sign-in and saves a
  finished unsaved one (consent), v1 `abandon`.

## Owed, named

- Multi-machine queue, borrow/lender, authorize-only
  handoff, machine checks + update step (v1 queue
  legs; this sheet is this computer only).
- Embedded login terminal in the terminal step
  (daemon terminal runs; sheet follows by poll /
  notification, no PTY paint or input in-sheet).
- Legacy-daemon terminal sign-in
  (`providers.accounts.sign_in`), success
  use-for-new-threads default switch, account flash
  in Settings, problem detail disclosure (error words
  paint plain), folder Choose… picker, code show/hide
  eye, paste-from / menu keyboard nav / message-file
  quote chips / quote persistence / blink-overline
  paint (carried from round11 staging lane).

## Verification

Unit tests: pick → browser start wire shape, browser
open-once, poll get, finish values (typed name, next
free colour, not default), summary + limits re-read;
paste restart, wrong-code clear + restart + redacted
debug, lost-ended + pickup-restart, mark/colour/name
helpers; close cancels, canceled-by-nobody failure,
stale-poll rejection. Paint test: sheet tiles, name
field, Continue queues start; sign-in card opens the
sheet direct. Seeded scenes unchanged by construction
(sheet closed, no limit cards seeded; marks paint
only on live usage surfaces), no Δ8 claimed. Not
release-ready: unsigned build, no device test.
