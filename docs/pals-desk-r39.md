# Pals desk (r39 lane PALS DESK)

Base: `origin/main` aa1a9a0. v1 judge: koko `6b5042c`
v0.5.0. Recorded from v1: `pals/PalDeskStrip.tsx`,
`ThreadPage.tsx` (mount: `pal && !blocking`, above the
composer), `transcript/store.ts` (`useChildThreads`:
`threads.list {parent_thread_id}`, 5s stale refetch,
live children merged over the cached copy, failures
silent).

## Audit (before this lane)

- The desk strip was the r38 Pals-chat owed item:
  delegated background tasks of a Pal were invisible
  in its chat, with no way to open one from there.
- `threads.list` rows dropped `parent_thread_id` and
  collapsed `delegation`/`subagent` into one `child`
  flag, so the v1 desk filter (delegated, or not a
  native subagent; running or awaiting approval)
  could not be expressed.

## Landed

- Wire: `ThreadRow` keeps `parent_thread_id`,
  `delegation`, `subagent`. New daemon command/event
  `PalDesk` runs `threads.list {parent_thread_id}`
  for the open Pal's canonical thread when the cached
  copy is older than 5s (one in flight, failure
  silent, last rows kept — v1).
- Merge (v1): fetched children in read order, live
  list-feed child rows replace their fetched copy in
  place and live-only children append; other parents
  never leak in. Filter: `(delegation || !subagent)
  && (running || awaiting-approval)`.
- Paint (v1 metrics): invisible when nothing is
  active; frosted 28px pill above the composer with
  the 1.4s pulsing dot (accent, waiting-amber when
  any task needs approval), verbatim summary
  (`1 background task running`, `N background tasks
  · A needs approval`, …), View/Hide + chevron
  (rotates when open). Expanded: 420-max card,
  radius 14, up to 4 rows (provider mark 14, title
  12.5/500 truncated, Running/Needs approval chip),
  `+N more running` past four. The list collapses
  when the last task settles (v1 effect). Hidden
  behind a blocking approval/question request, as
  v1 ThreadPage. Mounted in the transcript stack
  directly above the composer and on the empty Pal
  hero.
- Row press opens the background thread as an
  ordinary conversation (v1 `openThread`): Pal draft
  stashed, history via the ordinary transcript path,
  title from the desk row, and a list refresh does
  not yank the open child back to the sidebar
  selection. Offline press refuses named.
- Seeded scenes `pal-desk`, `pal-desk-dark`
  (expanded, five active incl. one waiting, a native
  subagent the strip hides) + CI snaps.

## Still owed (exact)

- Glass/frost backdrop + hover border-accent paint
  (Rune hover is fill-only here), keyboard
  Enter/Space on pill/rows beyond the button role,
  reduced-motion pulse freeze (no such setting in
  the shell yet).
- Multi-computer children (`machineId` open target;
  this client dials one daemon), the subagent/
  delegated composer bars behind an opened child
  (ordinary composer paints), Pal turn cards +
  memory receipts (separate owed items).
- Parity % vs 6b5042c refs: no desk reference frame
  captured; seeded scenes eye-checked only, no
  number claimed. Not release-ready: unsigned, no
  device test.

## Gate

fmt clean; clippy `--workspace --all-targets
-D warnings` clean local + CI; ohmyrust audit
--changed 0 errors; CI 51923106453 linux green
(fmt/clippy/test/snaps) at 328d7af, windows in
progress at record. Seeded `pal-desk` /
`pal-desk-dark` snaps from that CI run eye-checked
(expanded card, chips, +1 more, pill, composer).
