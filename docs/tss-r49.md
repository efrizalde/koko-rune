# R49 tasks/spaces/schedules behavior

Lane feat/tss-r49 (base origin/main 53e4a79; v1 judge
koko 7d6028d, read as text via gh api:
packages/koko-client/src/{problem,problems,types}.ts,
apps/gpuix/src/tasks/{loadFailure,loadFailure.test,
store,QuickAdd}.tsx/ts, problems/{sentence,toast}.ts).

## Audit of the owed list at 53e4a79

- Tasks: drag reorder, in-place title/body editing,
  BatchChips popover menus, tray pickers, cmd/shift-click
  pick, board hover checkbox still owed; structured
  `data.problem` was owed — landed here.
- Spaces: reorder/rail drag, logo/icon editor + upload,
  attention dots, per-space remembered chat,
  composer/notes/tasks/sessions scoping still owed
  (MoveToSpace "New space…" + move Undo landed r48).
- Schedules: account picking, fixed-machine picking,
  TimePicker popover, share, once-zone conversion,
  delete session choice still owed.

Smallest complete slice: tasks structured
`data.problem`. The daemon frame parser already read
kind/subject (for the steer requeue) but `call_rpc`
dropped it, so task failures painted the raw daemon
message ("Couldn't save the task: sqlite: …") and
LoadFailure sorted by substring ("busy" anywhere).

## Landed

- `parse_frame` keeps the whole problem v1
  `problemOf` accepts (kind validated against the nine
  `ProblemKind`s — unknown kind drops to legacy
  sorting — plus subject/title/hint) and the JSON-RPC
  code. Tasks list/mutation calls ride `call_rpc_full`
  and settle `TaskFailure { message, code, problem }`
  (v1 `asError`: hold the error, not its text);
  connection-lost and stopped-client settles are plain
  failures. Other surfaces keep message-only settles.
- Copy is v1 `describeProblem` for the kinds a tasks
  call can fail with (tool_missing/signed_out with
  `toolLabel`, permission, offline naming the subject
  machine, conflict incl. busy, invalid_input,
  not_found, update_needed, internal), with
  `plainSentence` deciding whether the daemon's own
  words may paint (jargon/exit codes/paths stay
  detail-only) and `legacyProblem` sorting when no
  problem rode along (too-many-requests busy,
  offline/paused/connection text, `not found:`,
  `invalid params:`, `method not found:`, permission
  text, then `kindForCode`). This client's synthesized
  "connection lost …" sorts offline, v1's
  `ConnectionClosedError` arm.
- Mutation failures paint v1 `problemSentence`
  ("{headline}. {body}", copy-details clause dropped)
  on the existing inline problem line; create names
  the title as v1 QuickAdd (`add “{value}”`).
  First-load failure paints v1 `loadFailureCopy`
  description (busy / can't-reach naming the machine /
  internal generic / else the described body) under
  the fixed "Couldn’t load tasks" title. Refresh
  failure keeps rows + problem line as before.

Seeded scenes unchanged by construction: seeded tasks
never fail a daemon call, so no parity % claimed and
none re-measured.

Tests: v1 loadFailure cases (structured busy, old
daemon busy text, offline machine named, sqlite
internal raw text hidden), structured conflict plain
body, code-only not_found, tool_missing send copy,
frame parse keeps code+problem and drops unknown
kind; existing failure-state tests updated to the
typed settle.

## Owed, named

Tasks drag reorder, in-place title/body editing,
BatchChips popovers, tray pickers, cmd/shift-click,
board hover checkbox; spaces reorder/rail drag,
logo/icon editor + upload, attention dots, per-space
remembered chat, composer/notes/tasks/sessions
scoping; schedules account picking, fixed-machine
picking, TimePicker popover, share, once-zone
conversion, delete session choice. Problem copy
beyond tasks (toast surface, daemon-worded subject
specials, machine/borrow naming) still owed
repo-wide. Not release-ready: unsigned, no device
test.

Gate: ohmyrust audit 0 errors, fmt clean, clippy
`--all-targets -D warnings` clean, 655 tests pass.
