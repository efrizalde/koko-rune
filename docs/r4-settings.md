# R4 settings + requests — first slice record

rust-anything recording from v1 `b482d8f` source (no v1
reference PNG exists for these surfaces yet; capture harness
for settings/requests is owed, so no Δ8 number is claimed —
snaps are judged visually against the transcribed geometry).

## Recorded from v1

- `settings/SettingsScreen.tsx`: 17 tabs in 3 groups
  (Personal: General, Appearance, Notifications, Keyboard;
  Coding: Agent providers, Accounts, Integrations, Tools,
  Skills, Plugins, Projects, Computer use; System: Machines,
  Paired devices, Background activity, Storage, About) with
  v1 labels/descriptions. Nav 256, pad 6/8/12, panel fill;
  "Back to workspace" 28; search field; group header 33,
  14/500 secondary; tab row 28+2, radius 6, glyph 16, label
  14/21, selected pill `--sidebar-accent-active`; footer
  machine dot + name. Content: heading 28/600 + description
  14/22.4 secondary, centred column max-width 680, pad
  26/34/40, bottom spacer 64. Breadcrumb `Settings  /  Tab`
  12 secondary at x328 in the titlebar
  (`settings/Breadcrumb.tsx`).
- `settings/controls.tsx`: Section title 14/600 pad-left 2
  margin-bottom 12; card radius 12, 1px border,
  `--app-settings-card-surface`; Row pad 18/16, gap 20,
  title 14/21/500, description 14/21.7 secondary max-width
  451; 30 pad under each section card.
- `kit/Switch.tsx` + `kit/controls.ts`: switch 32x20 r10,
  on `#0169cc`/`#3386d6`, off `#d4d4d4`/`#4a4a4a`, white 16
  thumb, travel 12. Accent same pair; primary/segmented
  thumb accent 0.12/0.26.
- Pane copy transcribed: General (`primary.tsx` New
  threads/Worktrees/Threads/Files), Appearance (Theme,
  Icons packs Anime-default/Kubai/downloadable, Privacy
  mask-sensitive, Reading math, Composer style, Editor
  autosave), Notifications, Agents (Updates, Installed
  agents, Delegation, Questions), Accounts (signed-in cards,
  Shared sign-ins; Claude Code never shared). Remaining
  panes carry their v1 section titles + first rows
  (`sections.ts`).
- `requests/README.md` + `Card.tsx` + `model.ts`: cards
  pause a turn; header glyph tile 24 r7, title, chip,
  `1 of N` badge; well radius 9; numbered choice rows
  min-height 32 r10, digits follow visible order, Decline
  last ("Decline and tell Claude what to do instead");
  titles "Run this command?" / "Apply this edit?" with
  "Run once" / "Allow … for this session" rows; decisions
  `allow_once` / `allow_always` / `decline`.
- Schedules is a rail page in v1, not a settings tab.

## Landed (feat/r4-settings)

- `src/settings.rs`: nav + search filter + all 17 panes,
  switch/select/segmented/button controls, requests queue
  card stack, schedules list page. Every control records
  the daemon-shaped `key=value` patch locally
  (`Settings.patches`); request answers record decision
  kinds. No daemon write is claimed.
- Main wiring: rail gear opens settings, rail calendar
  opens schedules, rail home closes both, Back closes,
  titlebar breadcrumb, scenes `settings{,-dark}` +
  `requests{,-dark}` (1280x820), snaps in `parity/`.
- Theme segmented actually switches light/dark.

## Owed

- v1 reference captures for settings/requests (CI harness
  like refs-r2) before any Δ8 claim.
- Daemon wiring: settings read/write RPC, providers.list
  for Accounts/Agents, requests queue from daemon events +
  answer RPC, schedules CRUD.
- Select picker-menu popovers (first slice cycles), settings
  search section/control ranking + landing, keyboard
  shortcut recording, deep pane editors (machines pairing,
  tools server editor, icon-pack downloads, storage meters
  with real numbers, keyboard registry exact chords).
- Rest of R4: search palette, find, onboarding, machines,
  terminal, tasks, usage, skills/plugins depth, dialogs.

## Refs + parity (feat/r4-refs, 2026-12-23)

v1 `b482d8f` refs captured in CI (run 51130215739,
artifact `r4-refs-b482d8f`), filed at
`parity/r4/reference-b482d8f/` (12 PNG + manifest).
Harness: `tools/refs/capture-r4.ts` +
`capture-v1-r4.sh`, workflow `refs-r4.yml` manual /
feat-branch only; fakedaemon profile `r4`
(`xtask/src/seed_r4.rs`). Whole-frame Δ8/255 vs seeded
Rune scenes, judged visually side-by-side:

| surface | light | dark |
| --- | ---: | ---: |
| settings-general | 91.33 | 88.42 |
| settings-appearance | 90.50 | 86.32 |
| settings-agents | 91.46 | 88.07 |
| settings-accounts | 93.39 | 89.91 |
| requests | 92.13 | 88.36 |
| schedules | 95.91 | 95.31 |

Mean 90.9. Visual: all six read as the v1 surface
(same nav/cards/copy/geometry); remaining diff is
brand glyphs (generic gear/asterisk marks), icon
colour, text antialiasing, theme-preview skeleton
detail. Dark scores lower because card/content differ
by 11 (> Δ8) so any geometry residue counts, while
light card/content differ by 6.

Daemon wiring landed (protocol read from v1 types):
`settings.get` document applied to controls;
whole-document `settings.update {settings, base}` on
known-key patches (seeded scenes keep the local record
only); `schedules.list` + `schedules.set_enabled`
(Pause/Resume on the open schedule); pending approvals
from `threads.get` painted as the front card, answers
via `approvals.respond` (`allow_once` / `allow_always`
/ `deny`); `settings.changed` / `schedules.changed`
refetch. Accounts seed now carries the full
`AccountSummary` shape — the pane crashed without
`projects`/`managed`/`can_sign_out`.

Still owed: schedule editor (detail is Pause/Resume
only), select menus, decline note field, question-card
depth, deep panes, brand glyphs, rest of R4 (search
palette/find/onboarding/machines/terminal/tasks/usage/
dialogs). Not release-ready: device test zero, unsigned.

## Storage depth (feat/r5-setdepth, 2026-12-23)

v1 `settings/Storage.tsx` + `kit/Button.tsx`/`controls.ts`
read at b482d8f. Landed in `src/settings.rs`:

- Terminal command history is the v1 row, not the old
  invented record switch: entering the Storage tab asks
  `terminals.history.list` (unscoped, on the terminal
  outbox; the panel re-asks its scope on open) for the
  kept count, description is v1's "{total} of {cap} kept
  on this computer. Commands run in Koko terminals, with
  their exit status; secret-looking commands are masked
  in lists." (plain stay-on-this-computer line while
  unanswered, counts grouped as `Intl.NumberFormat`).
  "Clear history" is disabled at zero/unanswered;
  pressing it swaps in destructive "Clear all" + ghost
  "Keep" (v1 confirm, kit destructive tint); Clear all
  is busy-guarded (no client / already clearing = no
  call, v1) and queues `terminals.history.clear` via
  `Terminals::clear_history`, settled by the existing
  terminal fold (total drops to 0, confirm paint gates
  off; a refusal names itself under the description —
  v1 toasts, no toast surface here — and the confirm
  stays up for retry). Tab re-entry resets the confirm.
- The sizes card paints v1's loading state honestly
  ("…" values, "Reading sizes…", no button, v1 copy for
  Images and files) instead of the old invented reclaim
  patch: `storage.stats` / `storage.reclaim` (+ progress
  notification, factory reset) still need a daemon
  command seam, so no sizes/action are faked.
- No seeded Storage scene exists, so no Δ8 is claimed
  for this pane; settings seeded scenes are untouched.

Still owed: storage.stats/reclaim seam + meters,
schedule editor (needs schedules.create/update daemon
commands — settings `Out` has no arm main drains),
select menus, deep panes. Not release-ready: device
test zero, unsigned.

The two `expect(dead_code)` seams on
`Terminals::clear_history` / `Out::HistoryClear`
(src/terminal.rs) are dropped in this lane now that
Storage calls them, so clippy stays green pre-merge.
