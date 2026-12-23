# v1 desktop delta audit: b482d8f (0.3.2) -> 8e4c057 (0.4.0)

Audit only. No v1 code was executed, built, cloned or run; sources are
`/tmp/koko-changelog.md` lines 1-364 (0.3.3-0.4.0, 303 PRs), `gh api`
PR text for the large visual items, and plain reading/grep of
koko-rune `src/` + `.github/workflows/ci.yml` at main `7b70a6b`.
Not committed, per instructions.

Classes: **(a)** visual/layout/theme (moves parity snaps),
**(b)** behaviour/interaction (desktop-visible, snap-neutral unless
noted), **(c)** mobile-only, **(d)** daemon/driver/release-only.
Rune status: `✗` missing, `◐` partial / pre-existing substrate only,
`✓` already has it, `—` surface itself not ported so the fix is moot
until it is. Status is from source inspection, not execution.

## Headline

1. **Re-baselining to 8e4c057 invalidates every dark parity ref.**
   #1583 makes Koko lime `#D8F795` the dark interaction colour
   (light keeps blue; dark primary tint 24% -> 16%; dark marks on
   solid lime). Rune has no lime token: dark accent is still blue
   `#3386D6` (`src/settings.rs:781`, `src/dock.rs:1507`, accent-fg
   `#8CC1F4`), rail_selected `#2F4356`, switch-on = accent. Every
   `-dark` scene in ci.yml (sidebar, transcript, composer, picker,
   dock x7, projects x5, settings x5, requests, schedules, palette,
   find, onboarding, machines, terminal, tasks, dialog) needs new
   refs and a token sweep, not a per-surface tweak. Light refs are
   byte-identical per #1583, so light parity survives.
2. **Two settings panes were redesigned** (#1559 providers,
   #1566 paired devices) and Rune's versions are the old shapes
   (details below). `settings-agents{,-dark}` refs are stale in
   layout, not just colour. There is no paired-devices scene at all.
3. **New above-composer / in-transcript furniture**: running-turn
   checklist strip (#1590), Steered label (#1587), reconnect shield
   replacing the banner pill (#1549), wavy event lines (#1151),
   compaction-row redesign (#1328), queued-message controls (#1389).
   Rune has none of these; transcript/composer/requests scenes do
   not seed any of them, so current Δ8 numbers would not catch them.
4. **The bundled kokod is still pinned to b482d8f**
   (`.github/workflows/ci.yml` windows job). Several desktop items
   need post-0.3.2 daemon surface and will be inert or must stay
   hidden until the pin moves: thread goal (#1000/#1568,
   `threads.goal.*`, `thread.goal.v1`), /btw (#1253,
   `threads.aside`), Claude todo tools for the checklist (#1590,
   daemon env), paired-device list/exposure (#1566,
   `access.tokens.list`, `access.exposure.get`), providers catalog
   count (#1559, machine registry), notifications-needs-you (#1480,
   daemon setting). Moving the pin is a separate decision from the
   UI delta; this audit does not assume it.
5. Everything else is a long tail of small desktop fixes on
   surfaces Rune has only partly ported (preview/browser, diff
   review, lineage, usage page, dictation, menus). They are listed
   so they are not lost, grouped by surface, but most are `—`/`◐`
   until the underlying surface lands.

Parity scenes in ci.yml today (67 snaps): sidebar-selected,
transcript, transcript-top, transcript-work, composer-draft,
composer-typed, picker-open, dock-{changes,history,files,editor,
pulls,previews,notes}, projects{,-filter,-activity,-search,-create},
settings, requests, settings-{general,appearance,agents,accounts},
schedules, palette, find, onboarding{,-agents}, machines, terminal,
tasks{,-board}, dialog-{confirm,rename}; most x light/dark.
No scenes for: paired devices, usage, notifications settings,
reconnect shield, checklist strip, steered label, wavy events,
compaction rows, queued tray, migrate dialog, thread context menu.

## Named items (detail)

### #1583 Koko lime dark theme — (a), all surfaces, ✗
Dark interactions (primary buttons, toggles, selection, focus,
caret/handles) go lime `#D8F795`; tint 16% not 24%; dark glyphs on
solid lime. Charts/syntax/info colours and user palettes unchanged.
Rune: blue accent everywhere in dark (`settings.rs`/`dock.rs`
`accent()`, `accent_fg()`, switch track, segmented thumb
`#273d51`-over-track comment in dock, palette brand `#A1B17F` dark
in `rest.rs:2721` is the old muted brand, close in hue but not the
token). Work: one token change + audit of every hard-coded dark
blue (`Tokens::pack` dark twins for blue glyphs, `rail_selected`,
picker/dock/settings accents), then re-capture all dark refs.
Light: no change.

### #1559 Settings providers redesign — (a)+(b), settings-agents, ✗
Opens on Agents tab (not Updates), installed first with version
beside name, aligned actions/switches, chevron reveals executable
path; six popular agents in 3-col grid below, "Show all" opens full
catalog (count from machine registry, 37 in fixture), search covers
all; Behaviour groups compaction threshold + background switch per
agent on one row, token cost visible, "How it works" disclosure;
settings search / thread links deep-link to the containing page.
Rune `agents_pane` (`src/settings.rs:1792`) is the pre-redesign
shape: Updates section first, OMP profiles, "Installed agents"
name+note+"Check for updates", Delegation, Questions. No versions,
paths, catalog grid, Show all, or behaviour rows. Scene
`settings-agents{,-dark}` exists but seeds the old layout.

### #1566 Paired devices redesign — (a)+(b), settings-devices, ✗
Was one row + button. Now: "Pair a device" card (explainer + the
page's one primary action, opens existing pair dialog unchanged),
reach strip (machine badges this-machine-first, "Reaches Studio,
Laptop and Mini", green "From anywhere, over Tailscale" vs amber
local-only, `access.exposure.get` re-read 10s, hidden on daemons
without exposure control), "Your devices" list (role, last use,
expiry, Revoke / Revoke all, revoked behind disclosure,
`access.tokens.list` polled 5s), empty/loading/offline states.
Search section retitled "Pair a device".
Rune (`src/settings.rs:2220`): exactly the old shape — "No paired
devices" value row + "Pair a device" row whose button only patches
a local key. No scene, no RPC. Needs new daemon calls (see
headline 4).

### #1587 Steered message labels — (a), transcript, ✗
"Steered" label above a user message once the agent accepts it
into the running turn, driven by the confirmed steering event;
regular prompts and question answers stay unlabelled.
Rune: no steer concept at all (`steer` absent from `src/`;
port-map already owes `queue.add`/`threads.steer` follow-ups).
Transcript scenes seed no steered turn. Blocked on the steer
send path, not just the label.

### #1590 Running-turn checklist above composer — (a)+(b), composer, ✗
Strip directly above composer while a turn runs: closed = one line
(progress ring, current step, done count e.g. 2/5), open = all
steps, scrolls after ~7 rows opening on current step; only for
plans of 2+ steps the turn has touched; approval/question card
takes its place; leaves at turn end; queued message sits above it.
Shared plan parser with thread details. Daemon side: Claude
sessions get `CLAUDE_CODE_ENABLE_TODO_TOOLS=1` so Claude emits
todos at all.
Rune: no plan/checklist strip, no plan parser (the only
"checklist" in src is dock Notes progress and task criteria).
Composer/requests scenes seed no running plan. Needs transcript
event folding for plan state + the daemon env change (pin).

### #1551 Migrate thread to project — (b), thread menu + dialog, ✗
"Migrate to project…" in thread context menu below "Hand off to
another agent": searchable same-machine project picker (excludes
own project and free chat, name/folder search, middle-truncated
paths), "Archive the original thread" ticked by default above the
search field, picking a row starts it (no confirm button); new
thread in target project with same agent/model/effort/permission/
title, first message carries transcript + old/new folder framing;
Undo toast restores original; hidden for Coordinator/child
threads. No daemon/protocol change (shares `transcriptText` with
Hand off). Also fixes missing glyph on "Never auto-settle".
Rune: no thread context menu surface in src (only palette
Settle/Archive/Snooze rows and a "Hand off" titlebar label), no
migrate, no transcript-carry builder. New dialog + menu needed;
no scene.

### #1509 Sidebar Settled naming — (a) copy, sidebar/projects, ◐
Projects-tab disclosure renamed Older -> Settled (one line in v1;
Activity/mobile/settings already said Settled).
Rune: Activity view already groups under "Settled"
(`src/projects.rs:283`), but the Projects view has **no
Older/Settled disclosure at all** — `project_block`
(`src/main.rs:2168`) paints settled threads inline, dimmed, with
only an Archived row. So in Rune this is not a rename; it is the
pre-existing owed disclosure (r1 audit §disclosure rows) landing
with the new name. `sidebar-selected`/`projects` scenes seed no
settled disclosure.

### #1549 Reconnect shield — (a)+(b), shell, ✗ (banner ◐)
Full-window shield while reconnecting / Reconnect in flight /
failed: nothing takes a click (pages, sidebar, rail, menus,
settings; titlebar drag + window buttons still work), centred
card (spinner + "Reconnecting to {machine}…" or reason +
Reconnect button, swaps in place), scrim delayed 300ms in / 150ms
out, focus to card, web views dimmed and cut out under card,
first-connection Welcome gets click-block only, no card.
Rune has the pre-shield design: floating banner pill over content
(`src/main.rs:2649` `banner()`, content stays clickable under it)
+ connecting/unavailable phases. `sidebar-reconnecting` is a
seeded state but not a CI snap scene. Work: overlay + input
blocking in `view()` (`src/main.rs:3694`), replace pill.

### #1490 Palette snooze/wake — (b), palette, ◐
One Suggested palette row beside Settle thread, label flips
Snooze thread / Wake thread by open thread's state, moon/alarm
glyphs, snooze shortcut caps (wake none), opens existing preset
dialog; archived threads get no row, running threads keep it.
Plus snoozing the last active row now advances (wraps) like settle.
Rune palette (`src/rest.rs:1763`) already has a "Snooze thread…"
row — but at position 14 (below Rename), clock glyph, no caps, no
Wake flip, and the snooze dialog's presets are recorded intents
(`threads.snooze` intent string, `rest.rs:5751`), not a live call;
no snoozed state on threads (Activity has no Snoozed section,
noted owed in `projects.rs:253`). Delta: move/flip/caps/glyph +
real snooze state + advance-on-snooze.

## (a) Visual / layout / theme — rest, by surface

Status is for the delta item, not the whole surface.

### Transcript / composer
- #1151 wavy event lines between turns (brand-accent waves, 16px
  gap/22px label, hover hints, ticket rows; dividers for session,
  model/effort, permission, branch, fork, rewind, pause,
  where-you-left-off, compaction, notices, schedules, delegation,
  PR merged; Appearance > Transcript > Event lines All/Important/
  None; thread menu > Events jump list) — transcript+settings-
  appearance, ✗ (no event-line rendering; settings-appearance
  scene would gain the control).
- #1328 compaction rows redesign (one row, shrink glyph in brand
  accent, before -> after sizes, `−88%` saving pill; folds
  start+finish) — transcript, ✗ (no compaction rows).
- #1228 provider-retry countdown + named automatic compaction —
  transcript, ✗. #1370 context meter marks auto-compaction, reads
  unknown after — composer meter, ✗. #1261 failed turn timed, not
  0s — transcript footer, ◐ (footer exists, timing source owed).
- #1389 queued-message controls simplified, Steer expands on
  hover/focus, icon actions + tooltips — composer tray, ✗ (no
  queue tray; busy send settles as error per port-map).
  #1134 pause one queued follow-up, #1161 queued edit remembered
  across restarts — same tray, ✗.
- #1149 compact-tray Stop-all alignment — composer, —.
  #1376 large-paste notice in compact tray — composer, ◐ (paste
  attaches >=32KiB as file; no tray notice).
- #1567 settings line names models as picker does — transcript,
  ◐. #1537 OMP edit targets shown, repeated thoughts folded —
  transcript-work, ✗. #1422 tool row says when agent read an
  image — transcript-work, ✗. #1163 edited-outside-folder notice
  — transcript, ✗. #1179 merged-PR waves after timestamp,
  #1191 long wavy labels kept in column — transcript, ✗ (needs
  #1151). #1383 subagent dividers readable in narrow panes —
  transcript/split, ✗. #1264 native subagent lineage/rendering,
  #1232 lineage keeps concurrent agents visible/separates side
  chats, #1236 provider logo per lineage row, #1373 Antigravity
  lineage + dismiss completed sidebar rows — lineage panel, —
  (dock.rs explicitly does not claim Lineage).
- #1487 fork/regenerate tooltips — transcript footer, ✗ (no
  tooltips in src). #1492 "Show more" immediately after sending
  long message — transcript, ◐. #1301 user-bubble footer inside
  hover area for short messages — transcript, ◐ (hover footer is
  absolute overlay already; exact geometry unverified).
  #1535 message shortcuts clear of narrow split chats —
  transcript/split, ◐.
- #1528 Mermaid fit-to-chat + smooth pan/zoom, #1210 reserve
  exact diagram height, #1334 notes preview tables/math/Mermaid —
  transcript/dock-notes, ✗ (no diagram rendering).
  #1494 math accents/argument commands inline, #1508 display
  formulas typeset in packaged builds, #1377 drop empty rows
  around nested formulas, #1416 display delimiters in indented
  code stay literal — transcript/dock-editor, ✗ (only a
  "Typeset math" settings toggle exists).
- #1485 inline HTML aligned during fast scroll, #1496 inline HTML
  controls don't flash on hover, #1589 interactive pages live
  while chat scrolls, #1592 page drawn across whole tab/full
  screen on Windows, #1387 visuals occlude floating overlays +
  accent contrast, #1162 interactive app card kept alive briefly
  off-screen — transcript visuals/webview, — (no inline-HTML/
  visual surface in Rune).
- #1203 completed subagent spinners stopped, side-chat loaders
  released — transcript, ◐. #1270 file name visible on long edited paths — edited-files
  card, ◐.

### Sidebar / shell / menus / icons
- #1548 chevron on sticky Activity section header —
  projects-activity, ✗ (headers are label+count rows, no chevron,
  not sticky). #1269 reveal current thread in sidebar — sidebar,
  ✗. #1213 hold project order while archiving, #1214 restored
  draft listed again, #1398 Archived count moves by whole batch,
  #1288 drop restored children from archived list — sidebar, ◐/✗.
- #1144 icons: Line pack default/first, Current -> "Koko
  Duotone", Use Animation switch (Reduce Motion wins) —
  settings-appearance, ◐ (Icons section exists as one pack row;
  no Line/Duotone/animation). #1207 icon semantics/solid fills/
  motion archetypes aligned, #1262 solid toggle pairs + wrong
  mappings fixed — all surfaces, ◐ (Rune glyphs are hand-drawn
  approximations; each mapping change is a glyph audit).
- #1209 capped morphing menus fade at cut edge, #1225 checked
  state exposed on menu rows — menus, ✗/◐.
- #1218 spaces: delayed switch indicator + rollback on failure —
  shell/sidebar, ◐ (spaces exist via palette; no indicator).
  #1282 wait for target chat load on space switch — ◐.
- #1184 dash-slop removed from user-facing copy — all copy, ◐
  (copy audit pass, no scene change expected beyond text).

### Settings / usage / notifications
- #1430 cache savings in dollars, #1372 usage page plan value per
  agent (per-agent price/multiple, legacy migration note),
  #1181 limit window durations shown — usage page, — (usage not
  ported; rail row only). #1146 Claude limit reset times + own
  wording when unreadable — accounts/usage, ◐.
- #1466 pull-follow quiet hours + per-event switches (7 kinds,
  whole-hour picks) in Settings > Notifications > Pull requests,
  #1480 "Only when a thread needs you" switch — settings
  notifications, ✗ (pane has only agent/terminal switches,
  `settings.rs:1696`; no scene for this pane).
- #1491 keyboard reference names missing built-in chords,
  #1413 warn about skipped saved shortcuts — settings keyboard,
  ◐/✗. #1202 settings category menu scrolls at short heights —
  settings, ◐. #1263 model alias not marked as model change —
  settings-agents, ◐.
- #1527 sign-in progress message while waiting, #1340 sign-in
  nobody cancelled is a failure (copy/state), #1438 permission
  card shows app in Finder, #1271 permission card app name as
  System Settings lists it — settings-accounts/requests, ◐/✗
  (macOS-specific parts — Rune is Windows-first; note, don't port
  blindly).

### Dock: diff / preview / files / pulls / notes / terminal
- #1353 rich Markdown preview in diff review, #1182 image/binary
  diffs + tighter row actions + auto-hide scrollbar, #1332 diff
  whitespace-ignore covers mixed hunks, #1488 diff comment quote
  truncation said, #1505 ambiguous edit steps stay on detail —
  dock-changes, ◐/✗ (diff patch view itself owed per port-map).
- #1493 RTF preview in file pane, #1363 HTML reports as inert
  text, #1504 server-page site icon in chrome, #1347 page title +
  audible state synced, #1351 server page errors in preview
  console, #1229 page console output panel, #1185 local bookmarks
  in built-in browser, #1285 Linux appearance limit named in menu
  — dock-previews, —/✗ (no webview/browser surface; previews tab
  is seeded). #1133 page through a message's attachments in
  preview — transcript/preview, ✗.
- #1145 files sort by name/size/recent with row meta —
  dock-files, ✗. #1379 search file contents across project,
  streaming — dock-files/search, ✗ (palette archived search only).
- #1384 follow PRs opened from a thread, #1234 follow a PR for
  updates, #1192 Bitbucket pipeline logs + re-run, #1305 cancel
  push from Git actions row, #1327 diff base picker reaches every
  branch — dock-pulls/changes, ◐/✗ (branch-base picker owed).
- #1400 terminal inserted-suggestion marked until edited/run —
  terminal, ✗. #1268 terminal announces recalled commands +
  caret line (a11y), #1143 terminal output exposed to screen
  readers, #1380 copy confirmations named "Copied" (a11y),
  #1317 agent turn status spoken (a11y), #1341 find count/zoom
  announced (a11y) — terminal/find/shell, ◐ (roles/labels exist;
  live-region announcements unverified).
- #1216 schedules: waiting proposals marked, run actions withheld
  — schedules, ◐. #1329 far snooze presets name the date —
  snooze dialog, ◐ (dialog exists, presets are intents).

### Picker / requests / misc
- #1147 model picker: Default tag on agent-default model (no
  separate row), compare control beside search replaces strip,
  select-mode checkboxes, count pill — picker-open, ✗ (picker
  exists; none of these elements). #1382 comparison routes kept
  in step with chip — composer/picker, ✗.
- #1484 requests: mostly Arabic/Hebrew card prose laid out RTL —
  requests, ✗.
- #1222 Copy contents on deleted-file notice — dock-editor, ✗.
  #1367 restore unsaved editor edits after crash — dock-editor,
  ✗.

## (b) Behaviour / interaction — rest, by surface

### Composer / transcript / queue / steering
- #1253 /btw side questions (card above composer, helper model,
  `threads.aside`) — composer, ✗, daemon-gated.
- #1000 persistent thread goal + #1568 slash-goal edit shows
  current goal — composer/transcript, ✗, daemon-gated. (Classed
  (b) here for its desktop UI; store/injection is (d).)
- #1432 prompt link prefills thread draft, #1186 shareable prompt
  links open as prefilled drafts, #1245 hidden tag chars stripped
  from prompt links — shell/composer, ✗.
- #1454 generic-typed images treated as images — attachments, ◐.
  #1502 paste large text inline with Shift — composer, ◐ (paste
  path exists, Shift variant unverified). #1424 pickers open after
  full-width punctuation — composer, ◐. #1423 fully-selected
  draft kept when dictating, #1238 composer editable while
  dictating — composer, — (no dictation). #1364 repeated side-
  question command treated as one — composer, ✗ (needs #1253).
- #1175 away send never queued blind after failed outbox read,
  #1215 encoded media names decoded without spelling a step
  elsewhere — composer/transcript, ◐/✗. #1160 copy reply while streaming — transcript, ◐. #1194 quote
  markers kept when copying quote/callout — transcript, ◐.
  #1524 menu fork refused with draft attachments/quotes,
  #1142 /fork from last reply — transcript/composer, ◐/✗.
- #1588 edited file opens in new tab — transcript->dock-editor,
  ◐. #1565 folder links open in system file manager —
  transcript/shell, ✗. #1201 PR opened from pasted link in search
  — palette, ✗.
- #1579 new chats follow checked-out branch — composer/new-chat,
  ◐ (new-chat is free-chat only; project create owed).
  #1176 typed text kept across adopted chat id — new-chat, ◐.
  #1171 upload-waited send doesn't clear newer draft, #1280
  mid-send draft listed until dispatched, #1150 unsent quote
  chips/comments kept across restarts — composer/sidebar, ◐/✗.
- #1415 promotion clears side-chat marker, #1378 discard side
  chat from its pane — side chat, —. #1388 handoff being written
  shown while switch executes, #1204 handoff carries unanswered
  attachments — switch/handoff, ✗.
- #1320 warn in thread when OpenCode stream keeps disconnecting,
  #1435 warn in thread when Codex MCP server fails, #1365 denied
  Claude tool call says why, #1172 model refusal explanation kept
  as transcript text — transcript notices, ✗.
- #1580 destination rows kept mounted during scroll jumps —
  transcript scroll, ◐ (perf/correctness, snap-neutral).

### Sidebar / palette / keyboard / shell
- #1408 assignable settle/reopen shortcut, #1331 shortcut search
  by modifier/key any order, #1386 shortcut recorder skips AltGr
  — settings keyboard, ◐/✗. #1375 menus/dialogs dismissed from
  keyboard close at once — shell, ◐. #1399 edit menu on combobox
  + rename fields, #1187 right-click edit menu for text fields —
  kit, ✗.
- #1410 locate a missing project folder — projects/settings, ✗.
- #1536 reconnect to running threads after same-protocol updates
  — shell/daemon client, ◐ (reconnect exists; update path n/a
  until updater exists). #1281 archive hold released on every
  navigation — sidebar, ◐.

### Dock / git / preview / terminal
- #1132 right-panel width shared across threads — dock, ◐
  (dock width state exists; per-thread vs shared unverified).
  #1183 tapping open PR doesn't stack duplicate page —
  dock-pulls, ◐. #1495 stage/unstage one hunk at a time — dock-changes, ✗.
  #1385 commit staged set by default, git writes held per repo —
  dock-changes, ◐. #1374 queued diff comments kept across
  restarts — dock-changes, ✗.
- #1335 drag preview region into composer, #1336/#1279/#1212
  Select-All copy whole file (painted/hard-wrapped/long Markdown
  variants), #1437/#1393 Select-All copy claimed/armed correctly
  — dock-previews/editor, —/✗. #1223 preview keyboard focus kept
  across bookmark actions — dock-previews, —.
- #1296 terminal pending paste dropped on blur/hide, #1316 wheel
  from scrollbar strip routed to program — terminal, ◐.

### Settings / accounts / machines (desktop side)
- #1242 device actions hidden on read-only machines — settings-
  devices/machines, ◐. #1344 manual refresh attempts refusing
  machine, automatic opens don't; #1530 stale mint refusal can't
  undo newer grant; #1436 don't ask refusing machine to help
  others; #1297 pause background sync on permanent refusals;
  #1298 stop dialing deauthorized machine; #1243 stop alternate-
  route probing after revocation; #1173 hold device-session page
  opens until sign-in completes; #1510 rearm phase timer —
  machines client, ◐ (machines RPC exists; these refusal/phase
  rules unverified in Rune).
- #1266 unsent draft kept when thread moves machine — composer/
  machines, ◐. #1224 probe live sockets short on foreground
  resume, #1227 lapse armed harness switches on window close —
  shell, ◐.
- #1426 Cursor session-start failure reason, #1455 Antigravity /
  #1474 Grok empty-model-list reason — picker/accounts copy, ◐.
  #1456 Grok compact from compact action, #1532 compact ACP
  thread when agent offers compact command — composer/transcript,
  ✗.
- #1477 bracketed changelog titles parsed as links — in-app
  changelog, — (no changelog surface).
- Perf-only desktop: #1503 composer token projection reuse,
  #1513 virtualize Markdown preview, #1397 skip no-op draft
  writes, #1190 skip unchanged thread rows, #1267 transcript
  update speed/replay traffic — snap-neutral, ◐ (Rune rendering
  model differs; take as budgets, not ports).

## (c) Mobile-only — ignore for desktop parity

#1581 (live-activity redesign), #1483, #1506, #1526, #1366,
#1381, #1392, #1394, #1395, #1411, #1342, #1343, #1237, #1272,
#1283, #1284, #1286, #1287, #1290, #1322, #1240, #1369.
(#1235 question-sheet body-pull is mobile-shaped; counted here.
#1583/#1508/#1377/#1416 have mobile halves but desktop halves are
in (a) above.)

## (d) Daemon / driver / store / release-only

No desktop surface of their own; several feed (a)/(b) items above
and only arrive with a kokod pin move.

- Usage/accounting: #1476, #1457, #1459, #1463, #1319, #1321,
  #1325, #1168, #1368 (cli).
- Goal/plan/orchestration: #1211, #1409, #1152, #1158, #1462,
  #1337, #1189, #1193, #1230, #1499, #1534, #1465, #1300, #1180,
  #1217, #1289, #1291, #1396, #1439, #1302.
- Drivers/accounts: #1569, #1233, #1299, #1497, #1425, #1352, #1362, #1169,
  #1188, #1148, #1157, #1205, #1303, #1304.
- Git/files/store: #1479, #1252, #1433, #1434, #1177, #1323, #1324,
  #1295, #1585, #1349, #1511, #1330, #1346, #1326, #1292.
- Events/rpc/ws: #1584, #1500, #1533, #1239, #1241, #1170.
- Schedules/delegation/machines daemon side: #1460, #1475,
  #1293, #1294, #1371, #1512, #1529, #1501 (prewarm; desktop
  feels it as first-turn latency only).
- Terminal daemon: #1333. MCP gateway: #1174, #1428 (cli).
  Rate limits: #1429. Permission: #1135. Attention policy: #1255.
  Perf baselines: #1401. Broker refactor: #1404. Tests: #1318,
  #1208, #1254. Release/security/packaging: #1586, #1525, #1345,
  #1348, #1339.

## Suggested order if re-baselining

1. Lime token sweep (#1583) + re-capture dark refs — blocks every
   dark Δ8 claim.
2. Cheap copy/geometry: Settled disclosure (#1509, with the owed
   disclosure), Activity chevron (#1548), palette snooze/wake
   row shape (#1490), picker Default tag (#1147, visual half).
3. Settings panes: providers (#1559), paired devices (#1566,
   needs daemon calls), notifications switches (#1466/#1480).
4. Shell/transcript furniture: reconnect shield (#1549),
   checklist strip (#1590), Steered label (#1587, needs steer
   path), migrate dialog (#1551), wavy events (#1151) +
   compaction rows (#1328) as one transcript-events slice.
5. Kokod pin decision (goal/btw/catalog/devices/notifications
   daemon surface) before promising 3-4 live.
6. Long tail by surface as those surfaces are ported (preview,
   diff review, lineage, usage, dictation).
