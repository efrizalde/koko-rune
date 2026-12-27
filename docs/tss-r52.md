# R52 tasks/spaces/schedules: schedule account picking

Lane `feat/tss-r52` off `origin/main` `30853b7` (r51
merged). v1 judge koko `7d6028d` re-verified latest at
lane start (`efrizalde/koko` main = pin/refs/bundled
kokod, no chase owed), read as text via gh api:
`schedules/{ScheduleEditor,homes,format}.ts(x)`,
`composer/{store,ModelPicker}.ts(x)`,
`shared/lib/{accountUi,accounts}.ts`,
`requests/accounts.ts`, `spaces/current.ts`,
`tasks/BatchChips.tsx`. Audit base `docs/tss-r51.md`
owed list.

## Audit of the owed list at 30853b7

- Tasks: drag reorder + CarryGhost, BatchChips popovers
  (tasks-in-run list with per-task remove, Separate/One
  run mode menu), tray pickers, cmd/shift-click pick,
  board hover checkbox still owed; batch send, selection
  bar, status/priority menus, in-place edit landed.
  All remaining items need drag or popover substrate.
- Spaces: reorder landed twice over (r51 dialog Move
  up/down, proj-r51 rail context menu + `spaces.reorder`
  optimistic/rollback); logo/icon editor + upload,
  attention dots, per-space remembered chat,
  composer/notes/tasks/sessions scoping still owed
  (project scoping via active space landed earlier).
- Schedules: fixed-machine picking + TimePicker columns
  landed r51; duplicate (paused copy + notice) and
  countdown landed r46; account picking still owed —
  the editor's Agent cycle always reset
  `provider.instance` to `default`, so a schedule on a
  named account could be painted from the daemon but
  never picked, and touching Agent silently dropped it.
  Share, once-zone conversion (`draftZone` keeper zone),
  move offer/always-on, delete session choice, picker
  popovers still owed.

Smallest complete slice: schedule account picking. It
needed the fetch seam r51 named (no held
`providers.accounts.list`), which is one read call in
the existing settings-call plumbing.

## Landed

- `Call::ScheduleAccounts` → `providers.accounts.list {}`
  (v1 `readAccounts`, non-mutation), queued on schedule
  editor open (existing + new; v1 `ensureLoaded` on
  editor mount). Settle parses rows with the existing
  `parse_limit_account` into held
  `Settings::schedule_accounts`; a refused read keeps
  the held list (v1 `.catch(() => {})`).
- Choices are v1 `accountsOfKind` order for the draft's
  agent: CLI account (`default`, painted "CLI account")
  first, then named accounts in list order; no listed
  account still offers the implicit CLI account (v1
  `pickerTabs` fallback). Blank named account paints
  "Account unavailable" (v1 `accountDisplayName`).
- Account row in the Runs-with card (after Agent,
  before Model) paints only when the agent has more
  than one account (v1 `multi`) or the draft already
  names a non-CLI instance, so a saved account stays
  visible before the list lands; an unlisted current
  instance paints "Account unavailable" (v1 marks no
  tab for a removed account). Cycle select here, as
  with Computer/Project/Agent (popover owed repo-wide).
- Picking patches `provider {kind, instance}` only —
  model/effort untouched (v1 `onAccountChange`).
  Needs-sign-in accounts (named + `needs_sign_in`/
  `signed_out` on a sign-in kind, v1
  `accountNeedsSignIn`) are skipped by the cycle,
  because v1 picking that tab opens its sign-in sheet
  instead of picking it; a current one paints
  "{name} · needs sign-in". A removed current instance
  cycles to the first pickable account. Duplicate
  carries the instance unchanged via `duplicate_draft`.

Seeded scenes unchanged by construction: the schedules
editor is unopened in seeded scenes and no accounts are
held there; no parity % claimed, none re-measured.

## Owed, named

Tasks drag reorder + CarryGhost, BatchChips popovers,
tray pickers, cmd/shift-click pick, board hover
checkbox; spaces logo/icon editor + upload, attention
dots, per-space remembered chat,
composer/notes/tasks/sessions scoping; schedules
ModelPicker popover proper (account tabs/color dots/
sign-in sheet route), MachinePicker popover rows +
Add a computer, TimePicker popover + centre-scroll,
share, once-zone conversion, move offer/always-on,
delete session choice, title-bar actions. Not
release-ready: unsigned, no device test.

Gate: see lane report (fmt/clippy/test + CI).
