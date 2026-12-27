# Behaviors still missing / partial — r49 audit

Audit 2026-12-27, lane `feat/audit-r49` off
`origin/main` `53e4a79` (r48 merged). Koko main
re-verified at lane start: `7d6028d`
(`7d6028db3a54f758dffb2b936c56197fc121367b`, v0.5.1)
= pin (`src/bundle.rs` `KOKOD_PIN`) = refs = bundled
kokod. No chase owed, nothing stale-pin.

Supersedes `docs/behaviors-r48.md` (off `f28121a`).
Sources: that audit, `docs/report-r48-merged.md`, and
the r48 lane docs (`docs/{comp,dock,fed,find,pals,
projects,set,theme,tss,tt,deliver}-r48.md`, their
owed tails). Docs only; v1 not run.

## Parity reproduction: exact (independent)

Seeded snaps from CI 52067998968 linux `snaps`
artifact at `9e0bc2e` (115 scenes; `53e4a79` on top
is the docs-only r48 report; windows job still in
progress at this audit, linux artifact present).
Refs extracted from the repo tree at `53e4a79`
(`parity/*/reference-7d6028d/`, 48 PNGs; sparse
checkout excludes `parity/`, so `git archive` to
scratch, nothing in-tree changed). Δ8/255 per
channel (bad px = any channel |Δ|>8), whole-frame
1280x820, 48 frames, per-frame 2dp half-even,
18 surfaces, mapping as r46–r48 (composer draft,
model-picker→picker-open, dock 7 tabs, sidebar
selected, transcript rich-bottom→transcript,
r4/r5 same-name; light unsuffixed, dark `-dark`).

Recomputed independently this lane: **18-surface
mean 96.4069% (3.5931 behind), per-image 96.0898%
(3.9102 behind)** — reproduces
`docs/report-r48-merged.md` exactly, every surface
and frame: dock 95.1386 (14 frames, worst frame
dock-editor-dark 94.28, 60,079 bad px), find
95.5400, projects 95.6700, transcript 95.7250,
terminal 95.7500, settings-general 95.8150,
settings-appearance 96.1250, picker 96.2750,
palette 96.3300, requests 96.5900, machines
96.5950, onboarding 96.5950 (96.96/96.23; light
31,893 bad px), schedules 96.6750, settings-agents
96.8050, settings-accounts 96.9650, tasks 96.9850,
sidebar 97.7300, composer 98.0150. Delta vs r47
merged (96.3685/96.0610, same refs) is the theme
lane's onboarding palette fit alone, as reported.
Residual is text AA/glyph weight; literal 100.00%
unreachable while AA differs. Seeded parity is not
behavior completeness — the rest is the gap. Not
release-ready: unsigned, no Grope device test.

## Landed r37–r48, excluded below

- r37: 6b5042c dark refs filed + first exact measure;
  Pals RPC wiring (connect/reconnect feeds, changed
  re-reads, card press `pals.open`, named refusals).
- r38: paste secret catcher; Pals create + groups;
  onboarding vs 6b5042c; projects panel/cards/search.
- r39–r40: Pals desk/receipts/transfer/learning, card
  menu, chat/settings/groups depth, Plan/Debug modes,
  onboarding startup gate, settle settings, batch send.
- r41: What's-new banner host, project-cleanup pane
  (per-project settle), Pals portraits bundled, square
  crop, requests Pals section seeded.
- r42: terminal menu keyboard nav, F2/⌘F/⌘K + palette
  spoken, uploaded avatar, federation clipboard
  send/paste, usage chart + provider filter.
- r43: pin chase to `9f61367` (delta audit only).
- r44: protocol tail, Pal avatar/pinned, worktree
  merge dialog, notes/RTL/keys/spoken lanes.
- r45: pin/refs/bundled kokod to `7d6028d`, muse kind
  recognition + Settings Muse Code section, editor
  find/replace + go-to-line, terminal custom glyphs,
  composer drafts, dock tabs/editor depth.
- r46: factory reset, terminal Paste from…, find
  `item_id`, queued-edit ref, Pals chat apps, member
  names + rename, tasks/spaces/schedules depth
  (digit keys, duplicate, countdown), export thread,
  palette/projects/requests bell.
- r47: AA sweep (rune pin `8ed148e`, HintedRgb fit),
  terminal JetBrains Mono, dock open-all diff tab,
  terminal/find scroll-on-search, Pals Group Details,
  quick-add scope chip, OMP profiles real, onboarding
  style picks write real stores.
- r48 (all 12 lanes merged, `53e4a79`; behavior
  slices, seeded paint untouched except onboarding):
  dock diff split layout + word-diff segments (both
  layouts, per-cell line comment); find
  closing-restore (offset+tail, hand-scroll cancels);
  projects agent + tag filter dimensions (wire tags
  normalized, summary/empty copy); transcript fence
  dark/color-theme Primer palette; Pals onboarding
  dialog (starter/preset/custom, model+setup,
  `pals.create`/`pals.update` + portrait upload);
  Settings General Default-agent/permissions select
  popovers (item-aligned, keyboard); federation
  `network.update_all` + result rows + friendly
  `ts_name` names + `is_behind`; composer queued-edit
  attachment seeding + banner Save + stash guard;
  onboarding backdrop palette AA fit (+0.6900
  surface); MoveToSpace "New space…" + move Undo;
  deliver zips from green `f28121a` (not merged head);
  this audit's predecessor (behaviors-r48).

Also excluded (verified real in r46/r47 audits, was
owed at r36): shortcut recording/rebind registry,
notification rows + test notification, Get Tailscale
URL opener, diff display menu, account
default/idle/project rows, quote persistence, declined
variants depth, tasks counts/search.

## Remaining, grouped

### 1. Federation / multi-machine (biggest structural gap)

- Per-machine daemon connections and merged
  threads/projects/tasks lists still owed whole
  (verified `docs/fed-r47.md`): no merged-list model,
  `machine_id`/`checkout_machines` never filled from
  remote daemons, no MachinesFooter/machine glyphs on
  remote rows; tasks, followed-PR, pull-follow, notes,
  Pals federation missing; schedules home-daemon only.
- Borrow opener owed: `open_account_queue` is
  engine-tested dead code, no UI opener; Add account
  never borrows; multi-machine queue/borrow/lender/
  authorize handoff/machine checks owed.
- Update-all landed r48, but v1's update-run store
  owed: persisted phases (downloading/restarting/
  failed), progress, per-machine Retry via that
  machine's own connection, restarting card status,
  spoken announcer; rows are the daemon's
  started/skipped answer, in-session only. No
  `ts_name` tooltip on the card name. SSH-add
  environment dialog absent; clipboard-auto, remove
  "stolen" variant + `also_remove`,
  `outbox.changed`/`network.changed` push following
  (re-read on entry/settle only) owed.
- Signed well-known identity proof before credential
  on direct routes: relay-only deviation, no
  direct-route dialling.
- Real second-machine verification: zero.

### 2. Pals (depth, no longer the shell)

- No parity reference frames for Pals surfaces (seeded
  scenes exist: desk/detail/settings/group/remote/
  receipts/export/card-menu); every Pals lane owes
  parity %.
- Drag reorder of Pal cards/groups; memory
  feed/popover, settings-search
  entries (`memory-scope`/`memory-entries`), scope
  select popover, delete confirm AlertDialog shape.
- Create/settings: full model-picker popover,
  multi-computer create target, picked-image preview
  bytes + drag-drop; glass card paint vs local token.
- Chat apps: blur commit, remove-confirm 4s expiry,
  busy spinner (dim stand-in), refusal copy is house
  shape not v1 `problemSentence`.
- Group detail: glass paint, member-row Enter/Space
  focus, older-page trigger, dialog focus/Escape.
- Desk/receipts/transfer: glass backdrop/hover,
  keyboard Enter/Space, reduced-motion freeze,
  multi-computer children, subagent composer bars,
  `outputOmitted` hydrate, `.kokopal` drag-drop,
  remote Pal conversation paint (named notice),
  working/unread marks, pal-thread list filtering,
  `pals.channels.changed` consumer.
- Learning: busy spinner glyph, switch slide, toast
  paint. Avatar bytes decode/cache for uploads beyond
  bundled presets; `pals.update`/memory conflict
  rebase UI (detection by message text, §8).
- Onboarding (landed r48) deltas: glass card paint
  (local token), inline catalog list not anchored
  `PalModelControl` popover, busy finish dims not
  spinner, Skip/Back/custom wait mid-save, refusal
  copy not `problemSentence`, starter cards no
  Enter/Space focus, no v1 ref frame / parity %.

### 3. Settings / selects / appearance

- Popover selects: General Default-agent/permissions
  landed r48 (item-aligned, keyboard); the rest
  still cycle-on-press (settle rows, schedules,
  pairing, compaction, quiet hours, max agents, rest
  of settings), each needs its anchor geometry.
  Landed popover owed: outside-press dismissal,
  type-ahead, fade/scale animation, focus return;
  agent options are the seeded `AGENTS` table (live
  `providers.list` order/disabled owed).
- Window material: persisted/read real, OS
  translucency effect owed (substrate). Icon set:
  cards paint, pick records only — v1 six artwork
  sets + downloadable packs unported. Composer style
  shape persists; flat/legacy + translucent paint
  effect owed.
- Muse tail (`docs/v1-7d6028d-delta.md`): onboarding
  tile (v1 `AGENT_ORDER` muse after grok-build;
  `src/orbital.rs` ranking still pre-muse), account
  sheet `OFFER_KINDS`/`TERMINAL_SIGN_IN_KINDS` muse
  login/logout commands, install-problem alias,
  model-name fallback `muse-spark-1.3`, provider mark
  raster (bot-glyph fallback outside Settings).
- Hardcoded/unported reads (honest unknown live):
  GitHub "Connected", Linear "Connect", skills
  "Synced", Marketplaces "2 sources", Driver "Ready",
  integrations/skills-sync/computer-driver/CLI status,
  About update check. Coordinator defaults placeholder.
  Added-agents (`acp.agents.list`) rows, harness-update
  records, Cursor SDK action, pairing
  `access.pairing.status` follow-up, tools args
  textarea, secret-field masking, sheet Escape/focus
  return, outside-press dialog close.
- Full ranked settings search (section/control rows
  every tab) + Setup Again/memory entries; storage
  `storage.reclaim.progress` subscription, media
  rewrite poll, stepped-bytes animation; theme
  cross-fade, live macOS appearance poll, catalog
  contrast values unaudited (all 0), image backdrops
  paint dominant tint, fonts preserved not rendered.

### 4. Composer / transcript / queue

- Per-turn interaction-mode override UI distinct from
  persisted pick; transcript
  `turn_started.interaction_mode` marker +
  `interaction_mode_changed` rendering (r40 owed tail).
- Queued tray subagent/task/helper sections (daemon
  data not held client-side), merge attachment-order
  confirmation, structured update previews, image
  thumbnails, steer toasts, Alt+Arrow move; draft
  attachments per-thread/persisted, group/project
  draft keys. Queued-edit (landed r48) deltas:
  inline image/media + mention/thread/pull reference
  parts still refuse editing (v1 re-uploads/rebuilds);
  attachment label tokens (`@image1`) not modelled,
  label word stays in text, chip saves unplaced.
- Secret catcher tail: secret wash, `$NAME` mention
  chip, draft-project workspace, secret
  request/prompt/form surfaces; project-scoped thread
  create (new chat free-chat only, draft-project state
  missing).
- Read-filename click → result-image preview; grouped
  "Read N images" wording; run summary/live-work
  exclude runtime-task/thought/undecided approvals;
  message/file/side quote chips (terminal source only),
  waiting quotes, stash reference chips, per-environment
  stash file, corrupt-file preservation for other prefs
  files, stash delete Undo.
- Migrate/archive/rename Undo toasts + rollback
  ordering; thread-carrying prompt links +
  permission/branch/worktree params; first-response
  stall probe; `wss://` native/OS roots (webpki only,
  no live wss daemon exercised); transcript footer
  clock UTC (§9).

### 5. Dock / editor / diff / notes / markdown

- Diff tab (r47 open-all, r48 split + word-diff):
  hide-whitespace filter, rich-markdown/binary
  previews, hunk stage/unstage control on hunk
  headers (needs daemon hunk-patch apply seam) +
  file verbs in card, find-match row lighting in
  split, commit-history picker in tab, preview-tab
  semantics; turn picker cycle not menu; colorblind
  diff palette. Split/word paint has no seeded
  scene — visual check owed on device.
- Editor: autosave delay slider (1s fixed),
  file-actions menu partial, multi-buffer tabs, syntax
  spans in live field, worktree threads read/write
  project root not `threads.files.*`, paint caps
  (read-only 1000 / gutter 5000 lines), no
  virtualization; dock fixed 538px, no resize; `+`
  menu is PANELS subset.
- PR/issue detail views (rows inert), sort menu
  cycles, issues first page only, followed-PR detail
  menu; artifact preview opens source tab (no webview
  ticket), publish never queues.
- Notes: no Notes page/gallery (filters/display/
  search/pin/delete/restore/move/recently-deleted/
  outline/thumbnails); editor plain markdown (no rich
  formatting, slash menu, images/assets, checklist
  toggle, three-way merge); quick draft not persisted.
- Markdown/file preview: SVG paint owed
  (`src/file_preview.rs` names the undrawable arm),
  table copy chord + arrow selection + drag-extend,
  RTF codepages beyond windows-1252/UTF-8, active
  heading tracking, per-file Preview/Source + wrap
  prefs; copy-file menus/video bar/remote download.
- Group/coordinator threads, additional folders
  (`root_id`), remote machines not modelled in dock.

### 6. Terminal / find / palette / keyboard

- Terminal: `terminals.visibility`/`activity.set`
  votes, agent-CLI menu, pane resize on window resize,
  account-menu keyboard nav, blink/overline paint,
  cursor blink/inactive outline, Ctrl+2 and
  Ctrl+Shift+- send nothing (no Rune keyChar),
  composed Ctrl+@ / Ctrl+_ encode, notifications toast
  surface, SGR-pixels deviation, machine submenu +
  Browser/Changes/PR/Review/Recap menu rows, menu
  anchor on resize. Real-kokod create/list/input:
  fake-daemon only.
- Find (closing-restore landed r48, offset+tail not
  v1 row anchor — same landing unless content above
  resizes mid-session): reading-row tracking /
  first-jump row seq, third-down placement
  (centre-unless-visible stands), folded code-block
  expansion, reasoning/tool raw-text painting,
  older-history paging (seam only), local dates
  (§9); thread switch while bar open keeps it open
  where v1 closes it.
- Palette/sessions: split capped at two panes,
  next-attention order, newest-first within tier (no
  `updated_at` in UI model, browse slice first 40),
  sessions agent/project filter chips + provider marks
  + machine scope; `koko://` copy-link spelling
  unverified.

### 7. Tasks / spaces / schedules / projects

- Tasks: drag reorder (v1 drag + CarryGhost),
  structured `data.problem` parsing, in-place
  title/body editing, BatchChips popover menus
  (inline rows + cycle stand in), tray
  provider/model/permission/project/worktree pickers,
  ProjectMenu/MoreMenu depth, cmd/shift-click pick,
  board hover checkbox, menu outside-close/anchor/
  keyboard nav, scroll-into-view.
- Spaces (MoveToSpace new-space + move Undo landed
  r48): reorder + rail drag, logo/icon editor +
  upload, attention dots, tile initials/colors, per-
  space remembered chat, composer/notes/tasks/
  sessions scoping.
- Schedules: account picking, fixed-machine picking,
  TimePicker popover (typed HH:MM stands in), share,
  once-zone conversion, move offer/always-on,
  summary countdown paint, delete session choice,
  title-bar actions.
- Projects (agent/tag filter dimensions landed r48):
  tag chips on thread rows + tag editor
  (click-to-filter), multi-folder new project + whole
  Folders dialog incl. `projects.roots.preview`,
  remote `projects.browse`, hover pin/archive rows,
  mark-all-read, Working/Snoozed/Settled sections +
  settle/reopen, reorder drag, rename/remove menus,
  sticky header; sidebar Snoozed needs daemon state.

### 8. Dialogs / toasts / usage / onboarding / errors

- Dialog kinds absent: fork-turn/fork, report, crash
  (depends on report sheet), move, provision, goal,
  worktree cleanup, folders, repositories, group,
  WhatsNew host depth (overlay landed r41; update
  surface rail badge/announcement/details + NetworkIntro
  host still owed), export streaming + sidebar context
  menu entry + problem-row treatment.
- Toasts: motion/hover-pause/close, Undo/Open actions
  repo-wide (notice pill stands in), delegated-child
  `rootOf`, summoned-card waiting lines,
  `describeTurnFailure` fold, toast click target,
  OS notification while unfocused (no Rune substrate),
  snooze-end reminder + archive-undo snooze restore.
- Usage: plan-value section/dialog, ActiveHours
  heatmap, rail hover UsageCard, untracked-provider
  filtering, account dot, draw-in/entry motion,
  forecast by-model sort approximation, totals may be
  low, no v1 ref PNG for Limits/dialogs/forecast.
- Onboarding: agent probes/install-sign-in actions,
  reveal stagger, waiting/installing overrides,
  install/sign-in/update terminal sheet, browser
  sign-in actions, enabled switch, Cursor SDK probe,
  QR dialog depth, import notifications polling (no
  `on_notification` seam), remote Choose-folder,
  ImportSummary handoff, `sessions.import_cancel`,
  arrival/FLIP animation, harness chips, Select-all/
  Clear wave, Others collapse, age lines, hero↔agents
  morph, OS reduced-motion, fixed 1280x820 geometry,
  scrim approximation, live-workbench preview, muse
  tile (§3), transcript density filter consumer,
  icon-motion paint, glass backdrop chip.
- RPC error codes dropped by message-only settle:
  CONFLICT `-32004`, method-not-found `-32601`
  detected by message text.

### 9. Timezone (single root cause, many surfaces)

No timezone database in build (verified:
`src/rest.rs`, `src/search_rpc.rs` name it): usage
reset line, transcript clock, snooze 9am presets,
find bounds/dates, schedule once/`full_when` all
UTC/as-is instead of local.

### 10. Seeded data / packaging / device / mobile

- Live state starts seeded (projects/recents,
  schedules, model catalog fallback) until daemon
  lists replace them; on list failure seeded rows can
  remain.
- Windows zips refresh owed from r48 merged
  `9e0bc2e` windows artifact (CI 52067998968 windows
  job still in progress at this audit); on disk are
  deliver-lane green `f28121a` zips (bundled kokod
  `7d6028d`, unsigned, SmartScreen may warn; hashes
  in `docs/report-r48-merged.md`) — never quote as
  the r48 merged build. Signing is Grope's cert
  decision.
- Grope's Windows device test: zero (scroll retest
  still pending) — biggest unknown; toast delivery,
  single-instance forwarding, Pals flows, factory-reset
  destructive path unexercised real.
- Bundled kokod: kill-on-exit abrupt
  (`TerminateProcess`, `src/bundle.rs`), graceful RPC
  shutdown owed; uninstall leaves
  `%LOCALAPPDATA%\KokoRune`; embedded payload
  uncompressed; dev builds embed empty payload;
  daemon compatibility file packaging check owed.
- macOS/Linux: no packaged build, no `koko://`
  registration (Windows-only). Mobile: no
  app/build/APK, whole surface owed (out of desktop
  scope, listed so not chased).
- Old `parity/*/reference-8b581ff/` dirs still present
  (whitelisted in `.gitignore`), deletion owed;
  Pals avatar Apache-2.0 attribution decision owed.

## Reading of the gap

r48 closed named slices across every surface (dock
split/word-diff, find restore, proj agent/tag
filters, fence theme, Pals onboarding, General
select popovers, update-all + friendly names,
queued-edit attachments/Save, MoveToSpace
new-space/Undo) and moved parity only where it
aimed: onboarding palette fit, 96.3685/96.0610 →
96.4069/96.0898 vs `7d6028d`, independently
reproduced exact above. What remains is still
concentrated: (1) federation merged-list model +
borrow opener (+ update-run store), (2) remaining
cycle-on-press selects, (3) timezone database,
(4) dialog kinds fork/report/crash + NetworkIntro,
(5) Pals depth (drag/memory popover/ref frames),
(6) dock diff-tab depth + notes page, (7) device
verification + merged-head zips. Everything else
is named polish/depth in §§3–8. Parity vs
`7d6028d` (latest koko main at audit) is
seeded-frame evidence only; behavior completeness
is this list, and release-readiness additionally
needs Grope's Windows device running it well.
