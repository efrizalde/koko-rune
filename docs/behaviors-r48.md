# Behaviors still missing / partial — r48 audit

Audit 2026-12-27, lane `feat/audit-r48` off
`origin/main` `f28121a`. Koko main re-verified at lane
start and before writing: `7d6028d`
(`7d6028db3a54f758dffb2b936c56197fc121367b`, v0.5.1)
= pin (`src/bundle.rs` `KOKOD_PIN`) = refs = bundled
kokod. No chase owed, nothing stale-pin.

Supersedes the 2026-12-26 audit vs `6b5042c` /
koko-rune `9112cb4` (r36). Sources: `docs/port-map.md`
Round37–47 rows, `docs/report-r{41,42,44,45,46,47}-merged.md`,
r40–r47 lane docs (their owed tails, esp. the verified
owed-list audits in `docs/fed-r47.md`, `docs/misc-r47.md`,
`docs/set-r47.md`, `docs/tasks-r46.md`), `docs/v1-7d6028d-delta.md`,
and code spot-checks named inline. Docs only; v1 not run.

## Parity method reproduction: exact

Seeded snaps from CI 52049780056 linux `snaps` artifact
at `d846233` (111 scenes; `f28121a` on top is the
docs-only r47 report). Δ8/255 per channel, whole-frame
1280x820, 48 frames vs `reference-7d6028d/`, per-frame
2dp half-even, 18 surfaces, frame mapping as r46/r47
(sidebar selected, transcript rich-bottom, composer
draft, model-picker→picker-open, dock tabs, r4/r5
same-name; light unsuffixed, dark `-dark`).

Recomputed independently this lane: **18-surface mean
96.3685% (3.6315 behind), per-image 96.0610% (3.9390
behind)** — reproduces `docs/report-r47-merged.md`
exactly, every surface and frame (worst dock 95.1386,
worst frame dock-editor-dark 94.28; best composer
98.0150). Method is sound; residual is text AA/glyph
weight (r47 refs audit: 96.6–99.8% of bad px within
1px of a ref edge, shift test best at 0,0), so literal
100.00% remains unreachable while AA differs. Seeded
parity is not behavior completeness — the rest of this
file is the behavior gap. Not release-ready: unsigned,
no Grope device test.

## Landed r37–r47, excluded below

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
- `network.update_all` absent; SSH-add environment
  dialog absent; clipboard-auto, remove "stolen"
  variant + `also_remove`, `outbox.changed`/
  `network.changed` push following (re-read on
  entry/settle only) owed.
- Signed well-known identity proof before credential
  on direct routes: relay-only deviation, no
  direct-route dialling.
- Real second-machine verification: zero.

### 2. Pals (depth, no longer the shell)

- No parity reference frames for Pals surfaces (seeded
  scenes exist: desk/detail/settings/group/remote/
  receipts/export/card-menu); every Pals lane owes
  parity %.
- Drag reorder of Pal cards/groups; Pals first-open
  onboarding flow; memory feed/popover, settings-search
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

### 3. Settings / selects / appearance

- Popover selects still cycle-on-press repo-wide
  (verified r47: `select()` in `src/settings.rs`);
  needs trigger-anchored overlay escaping card clip.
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
  thumbnails, steer toasts, Alt+Arrow move;
  attachment-carrying queued edit, draft attachments
  per-thread, group/project draft keys, banner Save.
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

- Diff tab (r47 landed open-all): split layout,
  word-diff segments, hide-whitespace filter,
  rich-markdown/binary previews, hunk stage/unstage +
  file verbs in card, commit-history picker in tab,
  preview-tab semantics; turn picker cycle not menu;
  colorblind diff palette.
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
- Find: reading-row tracking, third-down placement,
  position restore on close, folded code-block
  expansion, reasoning/tool raw-text painting,
  older-history paging (seam only), local dates (§9).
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
- Spaces: reorder + rail drag, logo/icon editor +
  upload, attention dots, tile initials/colors, per-
  space remembered chat, MoveToSpace "New space…" +
  move Undo, composer/notes/tasks/sessions scoping.
- Schedules: account picking, fixed-machine picking,
  TimePicker popover (typed HH:MM stands in), share,
  once-zone conversion, move offer/always-on,
  summary countdown paint, delete session choice,
  title-bar actions.
- Projects: multi-folder new project + whole Folders
  dialog incl. `projects.roots.preview`, hover
  pin/archive rows, Activity agent/tag filters,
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
- Windows zips refresh owed from r47 merged
  `d846233` artifact; on disk are deliver-lane
  `1b48e1e` zips (bundled kokod `7d6028d`, unsigned,
  SmartScreen may warn) — never quote as merged.
  Signing is Grope's cert decision.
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

r37–r47 closed the r36 audit's headline items (Pals
shell/wiring/surfaces, Plan/Debug, secret catcher,
batch send, clipboard federation, muse kind, factory
reset, diff tab, quick-add chip). What remains is
concentrated, not diffuse: (1) federation merged-list
model + borrow opener, (2) popover-select seam,
(3) timezone database, (4) dialog kinds
fork/report/crash + NetworkIntro, (5) Pals depth
(drag/onboarding/memory popover/ref frames),
(6) dock diff-tab depth + notes page, (7) device
verification. Everything else is named polish/depth
in §§3–8. Parity 96.3685/96.0610 vs `7d6028d` is
seeded-frame evidence only; behavior completeness is
this list, and release-readiness additionally needs
Grope's Windows device running it well.
