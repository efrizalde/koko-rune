# Find local dates r51

Lane `feat/tt-r51` off origin/main `82dbaa8`
(r50 merged, 96.4069/96.0898 vs koko `7d6028d`,
terminal 95.7500 / find 95.5400). Koko pin
`7d6028d` v0.5.1; v1 judge read as text at that
pin: `find/store.ts` (`findDay`/`findRange`),
`find/FindBar.tsx` (`whenLabel`).

## Audit first

The dispatch options were terminal pane
resize/notifications/agent-CLI depth or find
older-history paging/reading-row/local dates.
Terminal resize is already wired (pane
`on_layout` -> `resize_pane`, r50 fit-before-
attach) and r50 just closed the PTY lifecycle
basics; older-history paging is a daemon/main
slice (cursor + prepend + refetch merge) too
big to land honestly in one bounded lane.
Local dates is the named §6/§9 owed item whose
blocker — "no timezone database in build" —
turned out stale: the pinned Rune already
exports `LocalTime` (OS zone, DST included,
`localtime_r` / dynamic time zone on Windows),
already used by main/pals_detail. No new
dependency.

Gap, verified against v1 source: find's date
criteria are local days. `findDay` builds a
local `Date`, `findRange` sends local midnights
as UTC instants (`toISOString()`), `whenLabel`
paints the hit instant's local day
(`toLocaleDateString`). Ours sent UTC midnights
and painted the ISO date part — off by the
zone offset, 9 hours for a Tokyo reader: a
Dec 9 search missed Dec 9 00:00–09:00 local
hits and included Dec 10's first 9 hours.

## Change (`src/search_rpc.rs` only)

- `find_range`: bounds are local midnights
  spelled as UTC instants, via
  `LocalTime::at(..).offset`. `local_midnight`
  iterates from UTC midnight to the instant
  whose wall clock reads 00:00; a DST jump that
  skips midnight resolves to the day's first
  instant (01:00 wall), as JS `Date` does; a
  repeated midnight lands on the one real 00:00.
- `FindHit::when_label`: the instant parsed
  (`iso_secs`, zoned/fractional stamps, unreal
  days rejected) and labelled on the reader's
  clock; unparseable paints empty (v1 NaN
  guard). Bare-day stamps now paint empty
  instead of the date part — the daemon always
  sends the time.
- Seeded find scene: hits at 09:14/09:15Z label
  Dec 9 in UTC and Tokyo alike, so seeded paint
  is unchanged on the parity machines; a reader
  west of UTC-9:15 sees Dec 8, exactly as v1
  does there. No Δ8 movement claimed; find
  95.5400 / terminal 95.7500 stand.

## Tests / gate

- Pinned-zone unit tests (host zone never
  read): Tokyo +9 bounds (Dec 1 ->
  Nov 30 15:00Z, inclusive Dec 31 ->
  Dec 31 15:00Z), -5 and +5:30, US DST 2026
  spring/fall (23/25-hour local days),
  skipped midnight, repeated midnight; label
  day-flips both directions, zoned stamp,
  fractional seconds, invalid stamps empty.
- ohmyrust audit --changed: 0 errors
  (pre-existing warnings only).
- CI `52092291711` linux green at `33929b6`
  (fmt + clippy `-D warnings` + workspace test
  incl. the pinned-zone tests + snaps; windows
  in progress at record time, no windows claim;
  local cargo sat in the shared-target lock
  queue behind the other r51 lanes, CI is the
  gate of record).

## Left (named, not hidden)

- §9 timezone tail elsewhere (usage reset,
  transcript clock, snooze 9am, schedule
  `full_when`) still UTC/as-is — same
  `LocalTime` substrate now proven in find,
  each surface its own slice.
- Find older-history paging and reading-row
  first jump unchanged; already-in-view
  no-scroll (r50) unchanged.
- Not release-ready: unsigned, no device test.
