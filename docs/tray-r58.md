# Composer queued tray r58 — structured previews, tips/caps, refusal copy

Lane `feat/tray-r58`, base `merge/r56` `891b5a6`.
Judge: koko `a29d4c6` (`ComposerTray.tsx`
`QueuedRow`/`QueuedActions`/`SteerButton`,
`packages/koko-client/src/composerTray.ts`
`queuedPreview`/`fileLabel`, `delegations.ts`
`structuredMessageSummary`/`plainLine`/
`purposeLabel`/`messageSenderName`, Line `compass`,
read as text via gh api). Audit: merge gate +
attachment-order confirmation landed r56 `e204a32`,
image thumb/paperclip trailing r57 `584f835`,
Alt+Arrow move already in (button + row key handler
+ focus return), steer/move/merge refusals already
named. Taken here, basics first: structured update
previews (rows painted raw body words), action
tips + shortcut caps (none painted), and the
remaining generic refusal line.

## v1 record (a29d4c6)

- `queuedPreview`: a structured message reads from
  its parts before any words — relayed
  `thread_message` is `{Purpose} from {sender}`
  (purpose Task/Message/Question/Reply/Warning;
  no `from_thread_id` = Koko, blank title = Another
  thread) with `plainLine(body, 200)` detail;
  `agent_results` is `Result from 1 agent` /
  `Results from N agents` with agent titles joined
  `, `; `system_row` is its own text. Kind `update`
  paints the workflow (compass) glyph, title keeps
  its place, detail always gives way; a prompt's
  mention-label detail holds instead. Meta ink 0.42.
- `fileLabel`: paths past 32 chars keep folder +
  name (`@…/requests/ComposerTray.tsx`).
- Every queued action sits in a `Tip`: its label,
  Steer as "Send to the running turn"; shortcut
  caps only on the row the chord acts on —
  edit-newest-queued on the last row's edit,
  send-oldest-queued on the oldest row's Steer.
- Refusals name their action (`reportError`):
  remove / pause / resume follow-up, resume the
  queued messages (hold row), steer/move/merge
  already named in rune.

## Ported

- `features::queued_preview` gains the structured
  arm + `update` flag, `plain_line` (first non-fence
  line, link/emphasis strip, 200-char word-edge cap;
  chars for v1 graphemes, underscore emphasis
  approximated by token trim — named deviations) and
  `queued_file_label`.
- `queued_row`: update rows paint Line `compass`
  14/0.5 instead of the clock; detail Meta ink 0.42
  (was 0.55), prompt detail holds, update/paused/
  blocked detail shrinks; pal note ink 0.42.
- Tips: every action button + Steer pill carries
  `.help()` top-side; caps from the live binding
  (`queued_tip`) on the chord's row only. Rune help
  is one plain line, so caps ride after a middot
  instead of v1 key-cap chips (named deviation).
- Settle refusals: remove/pause/resume/resume-hold/
  edit each name their action; the generic "Queue
  update failed" line is gone. Still the tray error
  line, not a toast card (toast actions/motion owed
  repo-wide, behaviors-left §8).
- Seeded `queued-tray{,-dark}` rows are prompts:
  at-rest paint unchanged except detail ink 0.42,
  no parity number claimed.

## Left (named, not hidden)

- Reveal motion (v1 `revealTransform` slide/fade +
  queue slide/rise/leave), tray subagent/task/helper
  sections (daemon data not held), toast-card form
  of the refusals, title 70% / detail 45%/30% caps
  (Rune label has no percent cap here), seeded
  queued-tray ref recapture vs `a29d4c6`.
- Not release-ready: unsigned, no device test,
  scroll retest still pending.
- Gate: results in the lane report (targeted tests
  + fmt + clippy, `CARGO_BUILD_JOBS=1 nice -n 10`);
  CI on push is the gate of record.
