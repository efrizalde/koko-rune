# Round 66 titlebar: thread-details card

Lane `feat/r66-titlebar`, base `d537b01`, pin koko
`44e1640` (v0.5.7, current at lane start; the
thread-details trigger itself is the fa16153 #2329
delta, the card's glass tint the 44e1640 #2440 one).
Judge: v1 `environment/Panel.tsx`, `environment/
store.ts`, `environment/detailLayout.ts`,
`environment/detailParts.tsx`, `nav/TitleBar.tsx`
(read as text via `gh api`, read-only) +
`docs/refs-fa16153.md` / `docs/refs-44e1640.md`.
No parity number is claimed for this lane: no seeded
scene opens the card yet, so no frame measures it.

## Landed

- Trigger is live (was an inert placeholder): v1
  `PanelToggles` order (thread details, then right
  sidebar) in all three titlebar clusters, rendered
  only while a thread is selected (`threadId &&`),
  active tint while its card shows, press toggles.
- Floating card (v1 `EnvironmentOverlay`): 288 wide,
  padding 6, radius 12, `borderLight` rim, popover
  fill (the opaque fallback for the lightened
  `frostStacked` glass tint — Rune has no glass
  backdrop), 12 inside the thread content's trailing
  edge, dock width taken off that edge when the dock
  is open. Shows only on the home page with no
  settings/schedules cover (v1 `visible`).
- Open state per thread (v1 `restoreEnvironmentPanel`
  + `koko.env.open.<scope>`): opening remembers the
  thread, revisiting restores the card, switching
  threads or covering the page hides it without
  forgetting, trigger/header-close/Escape close and
  forget. Persisted to `thread-details.json` in the
  app data root (live only; seeded scenes stay
  closed), atomic tmp+rename, an unreadable file is
  left untouched and saves stay session-only.
- Rows painted from state already held, in v1 default
  section order: environment (machine name / `Remote`
  / local hostname) as the header row with the
  `environment-close` button, checkout
  (`checkoutLabel(worktree?.path)` — worktree folder
  name + `Worktree` hint, else `Local checkout`),
  then branch (+ ahead/behind hint), pull request,
  repository, changes (`Clean` / `N modified`) when
  the dock holds that thread's git read (seeded fold
  in seeded scenes). Rows are omitted, never
  invented, when no read exists. `DetailRow` metrics
  follow `detailParts.tsx` (28 tall, gap 8, padding
  8/6, 14px glyph, 13px label, 12px trailing).

## Still owed (honest gaps)

- Most v1 sections: editor, scripts, servers,
  automations, linked, tasks, lineage, side chats,
  usage/context/machine-load telemetry, pinned
  messages, thread note — and the section
  reorder/hide settings (`DetailSettings`) plus the
  header tools menu (`environment-tools`: refresh
  Git, open-in-sidebar, browser, terminal). The card
  therefore paints fewer rows than v1 and has no
  scroll/max-height body yet.
- Row menus/actions: running-in (copy path, terminal
  here, fork/move/remove worktree), workspace-folder,
  checkout, branch (copy, open repository, fork,
  history, switch branch), repository and pull-request
  actions, changes click-through to the dock, git
  actions (commit/push/PR/stash — hidden by default
  in v1, so its absence matches the default paint),
  group-thread rows, git-folder picker, loading and
  problem rows. Painted rows are inert.
- The card does not fetch git itself: branch/PR/
  repository/changes appear only after the dock's
  Changes read for that thread exists. v1 reads git
  when the panel opens.
- Motion: no slide-in/out (v1 `environmentMotion`,
  288px translate, reduced-motion/keyboard instant),
  no docked content inset (312), no keyboard-open
  autofocus distinction. Escape closes directly
  rather than after inner menus (none exist yet).
- Scope is the bare thread id; v1 keys persistence
  by `threadSyncKey(threadId, machine)`, so the same
  thread id on two machines would share one choice
  here. Machine label is `Remote`/hostname only —
  no per-machine name lookup (`machineNameOf`).
- Repository/pull-request/changes glyphs reuse the
  folder/branch glyphs, not v1 `N.repo` /
  `N.pullRequest` / dock changes icon; no chevrons
  on menu rows (no menus), no workspace-folder
  button beside the environment row.
- Card width does not shrink with a narrow content
  rect (v1 `min(288, dock.width - 24)`); top offset
  is fixed under the titlebar rather than from the
  published content rect.

## Tests

- `thread_details::tests`: toggle/restore/covered/
  forget per thread, `checkout_label` worktree-only
  naming, remembered-set round trip + unreadable-file
  block.
- Titlebar scene test: trigger order vs dock toggle,
  card opens on press, header close dismisses,
  trigger reopens and closes.
