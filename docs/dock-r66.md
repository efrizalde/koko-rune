# Round 66 dock: per-thread tab strip persistence

Lane `feat/r66-dock`, base `d537b01`, pin koko
`44e1640` (v0.5.7). Judge: v1 `44e1640`
`dock/store.ts` + `shell/persist.ts` (read as text
via gh api), `docs/refs-44e1640.md`,
`docs/dock-r63.md` owed list. Whole-frame dock was
91.0557 vs fa16153; r63 showed the drop is the
composer/sidebar delta in-frame, not dock paint,
and no parity number vs 44e1640 exists yet.

## Audit

- r63 landed the tab context menu + rename, but
  labels (and the whole strip) were session-only:
  switching threads kept the previous thread's
  tabs, restarting lost open/active/file tabs,
  preview mark, and every rename. v1 persists the
  strip per thread and restores it on switch.
- r63 also left `formatBytes` 1023.5 promotion
  owed in `src/dock_rpc.rs` ("1024 KB" just under
  1 MB).

## Landed

- Per-thread dock state in `device-prefs.json`
  under v1's key `koko.dock.thread.<thread-id>`
  (`home` with no thread), v1 `DockState` shape:
  `open`, `tabs`, `tab`, `width`, `instant:false`,
  `labels`/`preview` only when present. Panel ids
  are v1's; the File slot expands to
  `file:project:<path>` document tabs in strip
  order; `diff:`/`diff:<path>` round-trips the
  diff focus.
- Restore on first live context and every context
  switch (v1 `restoreChoice`): duplicates
  collapse, unsafe document paths (absolute,
  drive, `..`, NUL) and unknown ids drop, labels
  keep only for open tabs and re-cap at 80 units,
  preview keeps only on an open file tab, active
  falls back to the first tab, a thread with no
  saved strip starts closed/empty (v1 DEFAULT).
  Restoring alone never rewrites the file.
- Save drains in `tick`: any strip mutation —
  toggle, choose, close, move, bulk close, rename,
  keep-open, preview replace, direct picks —
  persists on the next poll when the serialized
  strip actually moved (v1 `setDock` identity
  guard + debounced `save`). Labels of closed
  tabs prune on save (v1). Sibling prefs in the
  file survive (read-merge, temp + rename).
- Tabs Rune has no pane for yet (agents, swarm,
  side + `side:<id>`, activity, project, map,
  tasks, devices, review, `browser:`/`terminal:`
  documents, `file:thread:` documents) restore as
  foreign: not painted, kept at their strip index
  with their labels, and the stored width is
  preserved verbatim — a Rune save never erases
  v1 state it cannot draw.
- `format_bytes` promotes at 1023.5 of a unit
  (v1 `binaryDiffInfo.ts`), with boundary tests.
- Test `dock_strip_persists_per_thread_with_
  rename_and_foreign_tabs`: restore validation,
  rename-through-menu persistence, foreign-tab
  and sibling-pref preservation, per-thread
  isolation.

## Named deviations / owed still

- No machine sync key (v1 `threadSyncKey`): a
  thread on another machine shares the local key.
- Dock resize still owed: width is preserved,
  not painted (fixed 538) or draggable; shared
  panel width (`sharedWidth.ts`) unported.
- Foreign tabs are invisible until their panes
  land; if the stored active tab is foreign, the
  first Rune tab shows and the next save records
  it. A `diff:` preview mark is not kept.
- Tab drag reorder, pointer-anchored menu, Open
  in main / Duplicate / Mute rows, image diff
  compare, artifact webview, Notes page
  (behaviors-left §5) still owed.
- Seeded paint unchanged by construction (no
  prefs path in seeded/test docks); no parity
  points claimed.
- Gate: `cargo fmt` applied, ohmyrust audit
  0 errors. Local targeted test/clippy did not
  finish under 12-lane compile load (load ~23,
  killed after ~23 min queued/compiling deps);
  CI on push is the compile/clippy/test gate.

Not release-ready: unsigned, no device test.
