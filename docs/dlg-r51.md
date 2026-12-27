# Round 51 dialogs: crash offer + report a problem

Lane `feat/dlg-r51` off `origin/main` `82dbaa8`;
v1 judge `7d6028d` (v0.5.1, pin = refs = bundled
kokod), read as text via `gh api` (not run).

## Audit (onboarding / dialogs / notifications)

`docs/behaviors-r49.md` §8 + code spot-checks. Already
landed and excluded: export thread dialog (r46, incl.
sidebar entry owed), WhatsNew overlay + startup arm
(r41), agent toasts + OS notifications while unfocused
(`src/notify.rs`, `src/agent_toasts.rs`), onboarding
startup gate + style picks + import engine, dialog
Escape stack (r50). Still absent: fork/fork-turn
(federation sheet, `fork/ForkSheet.tsx` 249 lines over
machine agents/provision/model catalog — not bounded
for one lane), report, crash, move, provision, goal
(editor landed), folders/repositories/group, toast
motion/hover-pause, onboarding agent probes/install
actions, import notifications polling. Picked the
bounded real slice: **report + crash**, end to end.

## Landed

- `src/report_dialog.rs` (new): v1
  `packages/koko-client/src/report.ts` core ported —
  `redact` (homes whole, pairing links, URL credentials,
  known token shapes, private keys, Cookie/Authorization
  headers whole, Bearer, credential `key=value` quoted
  and bare, long-run secret scan with UUID/word/hash/
  route exemptions, e-mail, quoted/Windows/UNC/`~/`/unix
  paths, user/machine whole names, IP/IPv6/LAN-host
  addresses with loopback kept; idempotent),
  `build_crash_report` (title hint 140 graphemes, crash
  head 4000 + log tail 4000, fences sized to content,
  body trims log-first until the issue address fits
  7000, so copy and submit carry identical text),
  `report_issue_url` (JS `encodeURIComponent` set),
  `clipboard_text`, `diagnostics_section` (10 entries,
  600-char sample clip, ISO last-seen).
- Crash file (v1 `shell/crash.ts`): panic hook installed
  early in `main` (never snap runs) writes
  `gpuix-crash.json` beside `daemon.log` in the KokoRune
  root — one slot, temp+rename, 0600 on unix, message +
  location, version/OS/arch/time. Next live start
  consumes it exactly once (rename-claim + delete before
  showing), a previous build's record is consumed but
  not offered, draft composed + redacted before the
  offer, log tail from `gpuix-errors.log` else
  `daemon.log` (32KiB, partial first line dropped).
- Paint (main): CrashOffer 440 ("Koko closed
  unexpectedly", Not now / Report a bug) and
  ReportProblem 560 (editable Title/Details,
  unrecognized-events offer with Add to report/Added,
  Copy report / Cancel / Open on GitHub, submit gated
  on a non-empty title, spoken line via the existing
  `spoken::report_problem_spoken`). Escape closes
  either (innermost, before WhatsNew). Copy writes the
  clipboard and notices "Report copied" or the refusal;
  Open queues the prefilled GitHub issue URL through
  poll's `open_url_then` and closes only on success,
  else notices to copy instead. Nothing leaves the
  computer until Copy or Open.
- Wire (features): `Call::ReportDiagnostics` =
  `diagnostics.unrecognized {}` on sheet open, settle
  folds entries or stays silent on refusal (older
  daemon), stale request ids drop.

Seeded scenes unchanged (no crash file in snap runs,
dialog closed by default), no parity number claimed.

## Deviations / still owed (honest)

- Staged screenshots absent: picker / paste staging /
  copy-image / remove rows and the Screenshots section
  are owed; composed text is the draft alone, exactly
  v1 with nothing staged. Spoken staged/removed lines
  already exist in `src/spoken.rs` for that slice.
- Report entry points beyond crash absent: v1 also
  opens the sheet from problem-row details
  (`problems/props.ts` onReport) and the runtime-error
  toast (`shell/errors.ts`); rune has no ProblemView /
  runtime safety net yet, so those entries land with
  that surface. `buildProblemReport` (non-crash draft)
  likewise owed with it.
- OS line has no kernel version (no substrate read);
  redaction machine names come from the environment
  (COMPUTERNAME), not the hub roster; daemon version
  not yet threaded into the draft environment.
- A worker-thread panic also records (v1 main-thread
  only; Rust hook has no main-thread marker).
- Fork/fork-turn/move/provision/folders/repositories/
  group dialogs, WhatsNew update-surface host depth
  (rail badge/announcement/details + NetworkIntro),
  toast motion/hover-pause/close + Undo/Open actions,
  onboarding agent probes/install-sign-in + import
  notifications polling/`sessions.import_cancel`/
  ImportSummary handoff: still owed per
  behaviors-r49 §8.

Not release-ready: unsigned, no Grope device test.
