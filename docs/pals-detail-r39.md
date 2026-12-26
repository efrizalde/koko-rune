# Pal detail pane (r39 lane PALS DETAIL)

Base: `origin/main` aa1a9a0. v1 judge: koko `6b5042c`
v0.5.0. Recorded from v1: `pals/PalDetailPane.tsx`,
`pals/palDetailHelpers.ts` (+ its test),
`dock/Dock.tsx` (a Pal thread's dock is this pane),
`transcript/store.ts` (`useChildThreads`),
`pals/channels/model.ts` (`statusChip`),
`settings/computerModel.ts`, `schedules/format.ts`
(`whenLabel`/`timingShort`).

## Audit (before this lane)

- The details toggle (floating chip, hero avatar,
  title-bar actions) opened the ordinary coding dock
  (Changes/Explorer/PRs/…) inside a Pal chat. No
  PalDetailPane, no tabs, no approvals ledger, no
  delegated-children or routines list anywhere.
- `pals.channels.changed` was dropped by the client;
  no channel list was ever read.
- Settings' Allowed-apps value read
  `/computer/always_allowed_apps`; the daemon document
  key is `computer_use` (protocol
  `ComputerUseSettings`), so it always painted
  "None yet" live.

## Landed

- `src/pals_detail.rs`: the pane at dock width —
  utility bar (settings gear, `PAL · v0.1`, close),
  editorial header (54 rounded-square portrait with
  state ring + pencil badge, name, status dot/words
  Ready/Working/Needs approval/Attention/Paused/
  Offline, tagline), model strip (provider mark +
  mono model label, amber "Select a model" until
  explicit; press opens settings Model page), and
  the Work/Safety/Mind/Device underline tabs with
  running/pending counts and the computer-ready dot.
  A Pal thread's dock paints this pane instead of
  the thread dock (v1 `Dock.tsx`); switching Pals
  remounts (tab/collapses reset, v1 keyed pane).
- Work: telemetry strip (Active/Routines/Tasks),
  Routines (schedules whose `thread_id` is one of
  the Pal's threads, v1 `matchPalSchedules`; top 4,
  cadence via `timingShort`, next via `whenLabel`,
  press opens the schedule editor, All schedules
  nav, collapsible), and delegated activity grouped
  Active now/Today/Yesterday/Earlier (v1
  `groupActivityThreads` rank + local-day buckets,
  collapsible, status glyph/words, provider mark,
  activity stamp; press opens the child thread).
  Children read `threads.list {parent_thread_id}`
  on pane mount and when stale >5s (v1
  `useChildThreads`), archived and plain-subagent
  rows dropped (`!!delegation || !subagent`); live
  list rows are not merged in (children are filtered
  out of the ordinary lists here), the stale re-read
  covers growth while the pane is up.
- Safety: Technical steps switch (the r38 toggle
  state) and Pause Pal switch (`pals.lifecycle`
  pause/resume), then the approvals ledger: pending
  + historical approval entries from the open
  thread's `threads.get` (v1 `extractPalApprovals`
  verbatim — classify, description fallback,
  outcome words, pending-first newest-first),
  category tag, relative age, pending wash,
  press expands the description (2-line clamp is a
  max-height clip here, no line-clamp in Rune yet).
- Mind: Voice & instructions pull-quote (soul, else
  description, else v1 empty copy; Edit → settings
  Personality), Soul|Memory ledger (`rev {version}`
  + studio date; memory count/Paused + latest date,
  press expands), expandable Saved memories
  (r36 `SavedMemories` mount, Manage → settings
  Memory), Chat apps rows from `pals.channels.list`
  (provider + `statusChip` words/tone, Connect/
  Manage → settings Chat apps; `pals.channels.
  changed` now re-reads), Switch Pal chips (first
  6 non-hidden peers, press opens that Pal).
- Device: Computer use card over the settings
  document `computer_use` + `computer.status`
  (asked on pane mount and enabled flips, v1):
  OFF/READY/SETUP state bar + label, enable switch
  writing the whole document with siblings kept
  (offline press refuses named, nothing faked),
  driver name (v1 `activeDriver` incl. the status
  `drivers` list, now parsed) + cursor words,
  setup warning, always-allowed app chips with
  remove, Open Computer settings; Browser use
  Coming-soon card verbatim. The Allowed-apps
  settings value now reads `computer_use`.
- Seeded scenes `pal-detail{,-dark,-safety,-mind,
  -device}` (+ CI snaps): seeded children/routine/
  approvals/memories/computer document.

## Still owed (exact)

- Preset portrait / uploaded avatar bytes in the
  portrait and peer chips (hue initial, house
  fallback); hover/focus rings on tabs/model strip/
  portrait (presses work, paint is static).
- Live approval ledger updates ride the transcript
  refetch (request cards' existing path), not a
  per-event block fold; earlier-history approvals
  beyond what `threads.get` returns are absent,
  as in v1's loaded blocks.
- Routines keep daemon list order (v1
  `sortedSchedules` order not ported); schedule
  holder/machine words not painted (single-daemon
  rows here).
- Chat apps management itself (settings ChatApps
  page) is still the named not-built line from r38;
  this pane only reads the list.
- Parity % vs 6b5042c refs: no Pal detail reference
  frame captured yet; seeded scenes eye-checked
  only, no number claimed. Not release-ready:
  unsigned, no device test.

## Gate

fmt clean; clippy `--all-targets -D warnings`
clean; ohmyrust audit `--changed` 0 errors (12
pre-existing warnings); full `cargo test` 476/476
(includes 5 new `pals_detail` tests: v1 helper
cases — relative/studio dates, activity buckets,
approvals extraction, children fold, schedule
match/channel chip); 5 seeded snaps eye-checked
(Work light/dark, Safety, Mind, Device dark).
`CARGO_BUILD_JOBS=1`.
