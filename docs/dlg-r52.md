# Round 52 dialogs: outside-press closes nav dialogs

Lane `feat/dlg-r52` off `origin/main` `30853b7`;
v1 judge `7d6028d` re-verified latest koko main
(v0.5.1, pin = refs = bundled kokod), read as text
via `gh api` (not run).

## Audit (export / fork / whats-new / onboarding)

- Export thread: dialog + header/sidebar entries
  landed (r46/r50); streaming + problem-row treatment
  still owed. Its v1 host is nav `Dialog`
  (`dialogs/ExportThread.tsx`), so outside press
  dismisses unless saving (`dismiss` busy guard) —
  rune had no scrim press.
- Fork/fork-turn/move: still absent, federation-sized
  (`fork/ForkSheet.tsx` over machine agents/provision/
  model catalog); not bounded for one lane.
- WhatsNew: overlay + startup arm + banner artwork
  landed (r41); update-surface host depth (rail badge/
  announcement/details, NetworkIntro) still owed. Its
  scrim already dismissed on press, but as a plain
  `on_press` (button role/focus) with no card swallow.
- Onboarding: style picks persist/apply (no
  intent-only picks; `onboarding_style.rs` test),
  import press starts the real `sessions.import_all`
  engine when scan rows exist (intent record only
  seeded/offline, nothing claimed), banner artwork
  ported with host surfaces owed. Agent probes/
  install actions, import notifications polling,
  `sessions.import_cancel`, ImportSummary handoff:
  still owed.
- Crash/report landed r51; both are nav `Dialog`
  hosts in v1 (`CrashOffer.tsx`, `ReportProblem.tsx`)
  with no rune scrim press yet.
- r50 named remainder: outside-press close for the
  nav-`Dialog` kinds, alert backdrop must not close.

Picked slice: **outside-press dismissal for every
nav-Dialog host**, alert kinds explicitly inert.

## Landed

v1 semantics at `7d6028d`: `nav/overlay.tsx` `Dialog`
closes on `onMouseDownOutside` (a kit popup inside
takes it first; busy `onClose` guards decline and the
dialog stays), `kit/AlertDialog.tsx` backdrop click
does NOT close. Kinds: Snooze, AddSecret,
environments AddMachine/AddSshMachine, ExportThread,
CrashOffer, ReportProblem, WhatsNew are nav Dialog;
Confirm, RemoveMachine, New/Edit/DeleteSpace stay
alert-shell inert (MoveProject is a v1 menu submenu,
rune dialog stand-in — outside close owed with its
menu form).

- `src/rest.rs`: `dialog_shell_nav` beside the alert
  `dialog_shell`; scrim `on_background_press` routes
  through `close_dialog`, so busy guards mirror
  Cancel/Escape exactly (join/ssh/secret refuse,
  secret value clears, snooze free). The card
  swallows its own presses (innermost handler), so
  an inside press never reaches the scrim. AddSecret's
  custom scrim gets the same pair.
- `src/main.rs`: export + crash/report overlays get
  scrim `on_background_press` (`close_export` keeps
  the saving refusal; `close_report` free) + card
  swallow.
- `src/whats_new.rs`: scrim press becomes
  `on_background_press` (no button role/focus) + card
  swallow, so an inside press cannot dismiss.

Seeded scenes unchanged (no dialog open in seeded
snaps; paint untouched), no parity number claimed.

## Still owed (honest)

- Focus return to opener, exit motion, kit-popup-
  inside-dialog outside-press precedence (no such
  popup inside these dialogs yet).
- Fork/fork-turn/move/provision/folders/repositories/
  group dialogs; WhatsNew update-surface host depth +
  NetworkIntro; export streaming/problem-row;
  onboarding probes/install, import polling/cancel/
  ImportSummary; toast motion/hover-pause/actions.

Not release-ready: unsigned, no Grope device test.
