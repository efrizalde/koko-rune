# Round59 projects parity: Activity fold persistence

Lane `feat/projpar-r59` off main `2d39651`
(pin `74e7be7`, parity 96.4961/96.2044, projects
95.7900). Owed list from `docs/projpar-r58.md`:
`threads.unread.set` daemon marks, nav
persistence, hover prefetch, activity status
glyph/dimming, Reveal fade.

## Audit

- `threads.unread.set`: only the method name is
  recorded in this repo (r58 doc); no params,
  token shape, or `threads.unread.list` row shape
  is recorded anywhere (`xtask` seed answers `[]`
  only). Inventing the wire shape would break the
  recorded-RPCs-only rule, so it stays owed whole
  until the v1 shape is recorded.
- Nav persistence was the landable slice: r58
  landed Activity section folds session-only,
  while sidebar prefs (`sidebar-prefs.json`,
  live-load only, poll-persisted on change)
  already carry project order, filter, hide-empty,
  group-by-worktree and worktree folds. The fold
  state simply was not in the document.

## Landed

- `activity-collapsed` in `sidebar-prefs.json`
  (`projects::prefs_json`/`prefs_parse`): folded
  Pinned/Active/Working/Snoozed sections survive
  a relaunch, matching v1 nav `activityCollapsed`.
- Settled is never remembered, per v1
  `rememberedActivitySections` as recorded in
  r58: `prefs_json` filters it out,
  `prefs_parse` drops a hand-written `settled`
  entry and forces Settled closed, joining the
  existing Projects-view pick that re-closes it.
- Junk rules mirror the neighbouring prefs:
  unknown section names drop, only literal `true`
  folds, a missing/non-object key leaves the
  defaults (all open, Settled closed).
- No RPC, no paint change: seeded scenes never
  load or write prefs (`prefs_loaded` gate), so
  rest frames are unchanged by construction and
  no Δ8 is claimed; projects 95.7900 vs `74e7be7`
  stands.

## Deviations / owed

- `threads.unread.set` daemon marks + token sweep
  (needs the recorded v1 wire shape first),
  hover prefetch, activity resting status glyph /
  settled-row dimming, Reveal fade/slide motion,
  pinFilled artwork. Not release-ready: unsigned,
  no device test.
