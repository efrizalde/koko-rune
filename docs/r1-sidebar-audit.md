# R1 sidebar audit — shell + sidebar port prep

Status: **audit only, no code** (2026-12-22). Companion to
[docs/rune-port.md](rune-port.md) §4 R1: app state skeleton, daemon
client on `task::serve`, connection/discovery states, rail + sidebar
(spaces/projects/threads, virtual rows), Koko `Kit` v1. Gate: sidebar
≥95.4% seeded (match the Exact build's 95.35 light / 95.28 dark),
light + dark, 1280×820, % pixels within Δ8/255 vs the v1 reference.

## Sources read for this audit

- **koko v1** `efrizalde/koko` at `b482d8f` (v0.3.2), read as text at
  that exact rev: `apps/gpuix/src/Sidebar.tsx`, `App.tsx`, `theme.ts`,
  `ui.tsx`, `sidebar/{model,rows,Window,visibleRows,windowRange,
  cards,activity,cursor,motion,reorder,marks,MachineBadge,
  MachineFilter,snoozeMenu}.tsx?`, `shell/{layout,window,
  windowChrome,appearance,ResizeHandle}.ts?`, `nav/{TitleBar,
  NavRail}.tsx`, `kit/{controls,highlightRing}.ts`,
  `platform/fonts.ts`, `shared/lib/kit/theme/theme.logic.ts`
  (sidebar token aliases only).
- **koko-v2** `~/workspace/koko-v2`: `crates/koko-core/src/sidebar.rs`
  + `sidebar/{rows,build,sections,classify,attention,tests}.rs`,
  `crates/koko-core/src/shell.rs`, `crates/koko-ui/src/tokens.rs`,
  `parity/{sidebar,shell}/LOG.md`, `scripts/parity/fakedaemon.py`,
  the seeded-capture job in `.github/workflows/mvp-build.yml`.
- **Rune kit** `~/workspace/rune-checkout/crates/rune-kit` (facade)
  and the canonical implementation it re-exports,
  `crates/rune-kit-core/src/shell/{mod,sidebar,split,split/*,pane,
  reorder,toolbar,titlebar}.rs`, `tokens/kit.rs`, plus
  `crates/rune-kit/examples/shell.rs`. Read as text only; nothing
  from that checkout was built or run.
- **This repo** at R0 (`e7f031b`): `src/main.rs`, `Cargo.toml`,
  `docs/framework-pin.md`, CI. Rune pin
  `82a3204237eab1f7bf89c5acae1ad5564d2e2dcf`; `rune-kit` is **not yet
  a dependency** — R1 adds it at the same rev (see §6.1).

## 0. Headline findings

1. **The parity reference and v1-at-`b482d8f` have diverged.** The
   seeded reference PNGs (`koko-v2/parity/sidebar/reference/
   selected-{light,dark}-1280x820.png`, captured 2026-12-09) show a
   **"Create coordinator" row inside every project**, a plain
   "Projects" header with filter + add icons, and no mark-all-read
   slot. v1 at `b482d8f` has none of that: coordinator creation is a
   hover icon-button in the project header (`sidebar/rows.tsx`
   `ProjectActions`), the header is a Projects/Activity view menu
   with a chevron, and mark-all-read holds a permanent (dimmed at
   zero) slot. Implementing `b482d8f` faithfully shifts every
   project block up ~30px against the old PNG and will score below
   the 95.4 gate through no fault of the port. **Decision needed
   before the gate is measured** (§7.1): re-capture the reference at
   `b482d8f`, or explicitly freeze the seeded scene to the
   reference era. Recommendation: re-capture; v1 wins conflicts is
   already the plan's rule, and the gate should measure the port
   against the thing being ported.
2. **Kit `Sidebar`/`SidebarRow` defaults do not match v1** and
   cannot be themed into matching on their own: row label is 13px
   (`k.ty.ui`), depth indent is 16px/level, row radius is
   `k.radius.md`, selected fill is `c.pressed`, list inset is 8px,
   section headers are 11px muted labels. v1 is 14px labels,
   20px/level indent, 8px radius, `--sidebar-accent(-active)` fills,
   6px inset, 14px/600 project headers inside an outlined card.
   `SidebarRow::title_style` fixes the font only. **Verdict: use
   kit `Sidebar` as the scroll/virtualization/keyboard chassis (or
   `Sidebar::body` with our own virtual list), build rows as custom
   `El`s.** Details in §6.
3. **Kit `SplitView` is close to the v1 shell but not the v1
   shell.** It gives a resizable/collapsible sidebar pane, 48px
   titlebar band (v1: 46px), 8px frame inset (v1: 8px ✓), rounded
   main card, grip resize with double-click reset and
   drag-below-half-min collapse. It has **no 52px nav rail**, its
   sidebar is flush on `bg_deep` rather than a card segment with
   0.6px `cardEdge` borders, and its toggle/shortcut defaults
   (⇧⌘B) are not v1's. Either wrap it (rail outside, custom
   titlebar, `frame_inset(8)`, hide its toggle) or hand-roll the
   frame from `PaneState` + plain `row()`/`col()`. §6.3.
4. **v2's sidebar view-model is the right spine but is one era
   behind v1.** `build_rows` + classify/attention faithfully cover
   projects/coordinator-first/pinned-then-recent/8-row cap/Older/
   Archived/Recents/children/filter/bell. Missing vs `b482d8f`:
   Activity view sections, Snoozed group rows, machine filter +
   gone-copy rows, empty-space row, hide-empty-projects, tag
   filter, mention reminders, per-thread draft pencil, settle/
   reopen affordance, sticky project header. And it carries one
   reference-era row v1 no longer has (`CreateCoordinator`). §5.
5. **The seeded scene is fully specified and portable** (§7.2):
   fakedaemon `sidebar` profile, click at (180,374) selects
   "Fix the flaky checkout test", Solid material, Geist, 1280×820.
   In Rune this becomes a `--scene sidebar-selected{,-dark}` state
   with the seed baked in as data (no daemon, no clicks), scored
   with the same `compare.py` Δ8/255 metric.

## 1. v1 shell geometry (exact)

From `App.tsx`, `nav/TitleBar.tsx`, `nav/NavRail.tsx`,
`shell/layout.ts`, `shell/ResizeHandle.tsx`. All logical px.

| Piece | Metric |
| --- | --- |
| Titlebar height | **46** (`TITLEBAR`), full width, window-drag |
| Nav rail width | **52** (`RAIL`), below titlebar, frame fill |
| Frame inset | **8** right + bottom only (no left/top inset; rail/titlebar are the frame) |
| Workspace card | radius **12**, `overflow: hidden`, sits right of rail, below titlebar, 8px from right/bottom edges |
| Sidebar panel | inside card, left segment; width default **256**, min **208**, max **480**; persisted `koko.sidebar.width`; narrow-window shrink: `max(208, min(stored, winW − 52 − 8 − 416))` (416 = dock min kept for content) |
| Sidebar panel paint | `material.panel` fill; radius 12 top-left/bottom-left only; border **0.6px** `cardEdge` on top/left/bottom (no right border — the content card's left border is the seam) |
| Content card | flex-grow; `material.content` fill; 0.6px `cardEdge` all sides; radius 12 right side, left radius 12 only when panel unmounted, else 0 |
| Resize handle | 16px invisible hit area straddling the seam (`left: width−8`), `col-resize`; 2px line at `left:7`, `t.border`, opacity 0→1 on hover/drag (120ms in / 200ms out, ease `[0.23,1,0.32,1]`; instant under Reduce Motion) |
| Panel open/close | width drawer slide 260ms open / 200ms close (`drawerSlide`, scaled by panel-duration setting); instant for keyboard toggles, Reduce Motion, 0ms setting; content mounts before width animates (two-frame arm); rows unmount after close completes |
| Rail buttons | 36×36, radius 10, glyph 18, column gap 6, top padding 6; active pill 36×36 radius 10 travels between destinations; settings pinned bottom (bottom padding 4 = 12−8 inset); tasks review dot 5px at top-right (5,5) |
| Titlebar divider | 1×20 at `left: RAIL + sidebarWidth`, top 13, white 9% dark / black 10% light |
| Window min | 900×600 (v2 tokens; scaled by zoom) |

At the parity size 1280×820 with default sidebar: titlebar
y 0–46; rail x 0–52, y 46–820; card x 52–1272, y 46–812; sidebar
x 52–308; content x 308–1272. The reference PNG confirms: sidebar
bg starts x=52, frame strip x 1272–1280 and y 812–820.

Shell states that affect the sidebar region (R1 scope):
connection phases (connecting/welcome/draft/thread-open/
unavailable — v2 `shell.rs` already models these, §5), onboarding
replaces the shell entirely (not R1), settings replaces panel +
content (not R1), tasks/schedules swap the panel body (not R1,
but the panel slot must accept a different body), panel
open/closed/peek is **not** a v1 feature — v1 has open/closed
only, no hover peek. Do not adopt kit `SidebarPeek` (behaviour
v1 doesn't have).

## 2. v1 sidebar anatomy (top to bottom, exact)

From `Sidebar.tsx` + `sidebar/rows.tsx` + `sidebar/marks.tsx` +
`sidebar/MachineFilter.tsx`. The panel is a column; only the row
list scrolls.

### 2.1 Header row (machine filter + search + bell)

- Row: padding top 8, bottom 4, left 6, right 8; align center.
- `MachineFilter`: flex-grow trigger, padding-left `rowIndent(0)`
  = 8, padding-right 2, radius 10, hover `--sidebar-accent`;
  leading mark 16px slot (laptop glyph 14 when "All machines",
  else 16px machine badge), label 14px `t.text` truncated
  ("All machines", or the single local machine's name — reference
  scene shows "This computer" with a green status dot + chevron);
  menu width 304.
- Search icon-button: kit `sm` (24px), glyph 15, tooltip
  "Search (⌘K)", opens palette (palette itself is not R1; the
  button and its state are).
- Notification bell: same 24px/glyph 15; attention dot 6px at
  (top 2, right 2) of the button, colour by top attention kind
  (blocked: dark `rgba(255,223,32,.9)` / light `#f0b100`; failed:
  dark `rgba(255,100,103,.9)` / light `#fb2c36`; done/mentions:
  dark `rgba(81,162,255,.9)` / light `#2b7fff`); click toggles
  attention filter, right-click menu (mentions, dismiss all).
  Reference scene: red dot present (the failed Beta thread).

Above this row, in the titlebar, sits the app-menu button
(twin-K logo + "Koko" + chevron, `TitleBar.tsx`) — shell, not
sidebar, but it is in every sidebar reference frame and must be
in the seeded scene.

### 2.2 Primary actions

- Container: column, gap 2, padding left/right 6, top 4, bottom 6.
- Each action row: height **28**, radius **8**, padding-left
  `rowIndent(0)` = 8, padding-right 8, gap `iconGap` = 4;
  16px mark slot, glyph 14; label 14px truncated, flex-grow.
- "New chat" (⌘N kbd appears on hover/focus, replacing the draft
  pencil; pencil 12px `muted .65` when a free-chat draft exists);
  active (free draft selected) fill `--sidebar-accent-active`,
  hover/focus fill `--sidebar-accent`, label/icon `t.text` when
  active else `resting` = ink 0.95.
- "Resume session" below it, same geometry, no shortcut.

### 2.3 Section label row (Projects/Activity + tools)

- Container: padding top 10, bottom 4, gap 4, inset 6/6.
- Row: height 28, padding-left 8, padding-right
  `actionInset(3)` = 2 + 3×24 + 4 = 78 (4 tools in Activity view
  → 102), gap 4.
- View menu trigger: height 26, radius 5, gap 4, label 14px/500
  ink 0.78 ("Projects" | "Activity"), chevron-down 12 ink 0.65;
  hover/open fill `--sidebar-accent`; menu min-width 164, checked
  items. Space name (when ≥2 spaces) follows as 12px
  `textSecondary` truncated; active filter summary follows as
  "·" + 14px ink 0.7.
- Trailing tools (absolute, right 2, 24px buttons, glyph 15):
  mark-all-read (disabled/dimmed at zero unread — slot always
  held), filter menu (min-width 192; Show all/pinned/working,
  hide-empty-projects checkbox in Projects view, agent list when
  >1 agent, tag list when tags exist, clear filters), add
  project; Activity view adds new-thread. Filter button is
  `active` when filtering (or hide-empty on).
- Sticky header: when the open project/section header scrolls
  past, a sticky copy pins under this row: card-header geometry
  (below), padding-left 7, fill ink 0.04, hover ink 0.075,
  project mark + 14px/600 name (or section name + 12px count),
  click scrolls back to the header; project actions ride along.

### 2.4 Row list (virtualized)

- Viewport flex-grow, min-height 0, position relative; rows are
  flat (`buildRows`, §3) with stable keys; windowed mounting with
  768px buffer (`KOKO_SIDEBAR_BUFFER`), native overdraw 128;
  unknown-height rows (message/empty-space/gone-copy) and pinned
  child rows stay mounted; focused/renaming/menu-open rows lease
  themselves mounted.
- Every row carries the 6px group inset itself (`INSET` padding
  left/right 6) because the virtual list ignores container
  padding. End spacer row height 6.
- Below-fold attention pill: absolute bottom 10, centred, height
  26, max-width 248, padding 10/10, radius 999, `t.surface` fill,
  1px `t.border`, shadow 0/2/8 black 18%; 6px kind dot + 12px/500
  label "N waiting below · title" / "N unread below · title";
  waiting beats unread.
- Surface enter: actions + list rise 4px when the panel appears
  after launch (not at launch, not from keyboard).

### 2.5 Machines footer

- Row: min-height 28, margin left/right/bottom 6, padding-left 8,
  padding-right 8, gap 4, radius 8, hover `--sidebar-accent`;
  12px/16 label `muted .72` (machine/queue summary); click opens
  machines settings. Present in the reference frame's bottom
  region only as empty space when nothing to report — verify
  against the seeded scene before assuming it paints.

### 2.6 Row geometry (all kinds)

Constants: `markSlot` 16×16 centred, `iconGap` 4,
`rowIndent(level) = 8 + level×20`, label inset (level 0) =
8 + 16 + 4 = 28 from row padding edge. Rows 28px tall, radius 8,
14px text (the `rows.tsx` header comment is the spec).

| Row kind | Slot height | Paint |
| --- | --- | --- |
| project / section header | 28 first, **40** otherwise (12 top padding) | card header, below |
| thread | **30** (28 + 2 top padding); **48** in Activity view (46 + 2, second line) | below |
| child | **32** (28 + 3 top + 1 bottom) | below |
| more / older / snoozed / archived / no-threads | 30 | disclosure rows, below |
| recents header | **40** (12 top + 28) | below |
| message / empty-space / gone-copy | auto (null) | below |
| frame adjustment | first +2 top; last +4 (3 bottom + 1 border); only +6 | project thread-group outline, below |

Project thread-group outline (`cards.ts` + `motion.tsx`
`threadFrames`): the rows under an open project paint one card
outline between them — first row gets 2px top padding, last row
3px bottom padding + 1px bottom border with 12px bottom radii.
The header is the card top: height 28, 1px border ink 0.12 on
left/right/top, 8px top radii, bottom border + 8px bottom radii
only when closed (open: 1px bottom padding instead). Header
fill: ink **0.04** rest (`PROJECT_TINT`), 0.075 hover, 0.09
active-draft, 0.16 file-drag-over. Header content: padding-left
7 (one less than rows — border compensation), padding-right
`actionInset(2|3) − 1`, folder/group/project-favicon mark 16px
ink 0.95, name 14px/600 `t.text` truncated (tooltip only when
truncated), collapsed aggregate status glyph, draft pencil.
Trailing actions (24px, glyph 15, hover-revealed except sticky):
create-coordinator (only when none), new-thread, collapse
chevron (ink 0.55, 0.9 on hover). Rename: inline field height
20, padding 4/4, radius 4, 1px `--ring` border (red on error),
14px, saving opacity 0.65.

Thread row: padding-left `rowIndent(depth)`, radius 8, gap 4.
Leading: provider mark 12px in the 16px slot (Claude `#D97757`,
Codex `t.text`, others per `providerMarks`), or coordinator mark
14px ink 0.76 with "Coordinator" label. Title 14px truncated
(marquee-scrolls on hover when overflowing: 28px/s, 350ms delay),
colour: `t.text` selected/hover, `resting` ink 0.95 otherwise,
settled/older dimmed to secondary. Trailing cluster, in order:
mention `@`/`@N` 11px/600 `t.link`; tag chips (16px pill, radius
999, padding 6/6, ink 0.07 fill / 0.16 active, 11px/500 ink
0.72); pending word 10px/500 amber (dark `rgba(255,210,48,.9)`,
light `#e17100`); worktree glyph 12 muted .55; relative time
12px secondary (only where the row shows it); status glyph slot
15×15 (below); hover actions swap in over the resting glyph
(pin/archive/etc., 150ms fade + 4px slide from right, 100ms out).
Selected fill `--sidebar-accent-active`, hover
`--sidebar-accent`; press darkens/lightens the fill
(`pressRow`); keyboard-cursor row adds a **2px inset ring**
`--color-border-focus` (never a border — size unchanged).
Offline remote thread: opacity 0.5. Activity-view second line
(top 24, height 18, at label inset): project mark + 12px
secondary project name (or "Free chat"), remote machine
server glyph 14 + 12px/500 name, max-width 80.

Status glyph priority (15×15 slot, cross-swap 250ms):
pending (hourglass 13 amber) > working (MatrixLoader, 1600ms
cycle) > failed (octagon 13 `t.red`) > monitoring (radar 13
muted .75) > unread (envelope 13 `t.link`) > pinned (pin-filled
12 muted .34) > none. Shape + colour, never colour alone.

Child row: like thread, indent by depth, tree connectors
(stem at `6 + rowIndent(level) + 8`), disclosure chevron 24×24
hit area radius 6 at the parent stem, phase word, result mark
(red dot failed / stop 8 muted .45 / check 12 muted .55),
settled dimming (`settledInk`: ink 0.57 dark / 0.64 light).

Disclosure rows (more/older/snoozed/archived): height 28,
padding-left 8, padding-right 8, radius 8, hover accent, chevron
12 muted .65 in mark slot (archived: archive glyph 12), label
14px muted .58 truncated ("Show N more" / "Show less", "Older",
"Snoozed", "Archived"). Recents header: same row, label
"Recents" muted .58 + chevron, no mark slot. No-threads: label
at label inset, padding 4/4, muted .48, line-height 20.
Message row: padding 14/14, 8/8, wrap, label line-height 21
muted .48 (.6 with action), optional ghost sm button
("Show all threads" / "Show empty projects"). Empty-space:
padding 16/16, 8/8, gap 10, title 13px/500/19.5, description
12px/18 secondary, add-folder affordance.

Keyboard: F6 enters the list (cursor = current row, else open
thread, else first stop); ↑/↓ move without opening (clamped,
labels/empty states skipped; focusable kinds: project, section,
thread, child, more, older, snoozed, archived); Enter opens/
toggles; ←/→ fold/unfold; Home/End; F2 rename; `t` tags;
Shift+F10/context-menu key opens the row menu; region ring 1px
inset `--ring` on the whole panel when sidebar is the active
keyboard region. Row menus (context): thread (open, split, pin,
rename, tags, snooze, settle/reopen, archive, copy reference,
fork, move to space…), project (new thread, coordinator, rename,
move up/down, add repo/group, remove…), exact sets in
`rows.tsx` — R1 needs the menus that seeded/hover states touch;
full menu parity can trail the gate but no placebo items.

Drag: project blocks reorder as a unit (`reorder.tsx`, frame
outline included); thread drag to split; file drop on project
header (fill ink 0.16) and thread rows. Motion: disclosure
chevron 220ms; arriving rows rise; icon swaps 250ms; hover
reveal 150/100ms; all Reduce-Motion aware. Parity scenes are
still frames — motion must not move the resting layout.

## 3. v1 row model (`sidebar/model.ts` + `activity.ts`)

`buildRows(input) -> Row[]`, flat, keyed. Projects view:

- Projects in user order (`projectOrder`, unranked after),
  filtered to active space; free-chat project excluded (its
  threads are Recents). Hide-empty-projects and filter/attention
  narrowing can drop projects (rules in `model.ts`: drafts,
  omitted counts, gone copies, visible children count as
  content; archived alone does not).
- Per open project: coordinator thread first, then pinned, then
  recent (input order); snoozed threads split into a Snoozed
  group (wake order), inactive into Older (`inOlder` attention
  signals), rest recent; children nest under parents
  (`nestedThreadRows`, default-open when a child is working,
  explicit expansion remembered); at most **8** top-level rows
  (`MAX_PROJECT_THREADS`) until "Show N more" (omitted daemon
  rows count in N and load on press; with an Older group they
  load from there); gone-copy rows first under the header;
  "No threads yet" when empty; Archived row when archived
  count > 0. Closed project: header only, with aggregate
  status. Filter/attention mode: projects force-open, only
  matching threads (plus their nested children), no
  more/older/archived rows.
- Recents: free chats, recent order, cap 8, disclosure
  (collapsed state keyed by free-chat id); shown when free
  threads exist or a free draft is selected.
- Empty states: no projects (message, or empty-space in a
  space), attention-caught-up, hidden-empty, filtered-empty —
  exact copy in `model.ts`/`filterEmptyText`.
- Side chats are hidden from roots except under attention
  filter. Draft targeting a project marks its header active;
  composer drafts mark project/thread rows with the pencil.

Activity view (`activityRows`): sections pinned / active /
working / snoozed / settled (in that order), each a section
header with count, collapsible (settled starts collapsed and
its collapse is not remembered across view switches); thread
rows are the 48px two-line form with project name; settle/
reopen affordance per row; omitted settled rows surface as a
"more" row in Settled.

Filters: threads all/pinned/working × agent × tag, plus bell
attention filter (attention items + mention groups). Machine
filter narrows projects/threads before `buildRows`
(`filterByMachine`; free chats always pass).

## 4. Tokens (resolved values)

v1 colours are computed (`theme.ts` over the desktop theme
builder + material coats), not literals. Solid scope
(`KOKO_OPAQUE=1`, the parity condition) resolved values below are
v2's transcription (`koko-ui/src/tokens.rs`, recorded from
executing the reference theme builder) cross-checked against the
reference PNG pixels for this audit: light sidebar
`#E7E6E1` = PNG (231,230,225) ✓, frame `#DEDDD7` vs PNG
(222,221,215) ✓, content `#F1F0EA` ✓; dark sidebar `#1E1E1E` ✓,
frame `#2A2A2A` ✓, content `#151515` ✓. Selected-row composite
in the PNG: light (223,222,217) on sidebar (231,230,225), dark
(38,38,38) on (30,30,30) — the scene target whatever alpha
produces it.

| Role | Light | Dark |
| --- | --- | --- |
| frame (titlebar/rail/gutters) | `#DEDDD7` | `#2A2A2A` |
| sidebar/panel surface | `#E7E6E1` | `#1E1E1E` |
| content surface | `#F1F0EA` | `#151515` |
| surface-under | `#F1F0EA` | `#141414` |
| panel/card | `#F3F3EE` | `#171717` |
| popover | `#F2F1EC` | `#2E2E2E` |
| text | `#151515` | `#F1F0EA` |
| text secondary | ink 152/255 | ink 158/255 |
| text tertiary | ink 101/255 | ink 84/255 |
| border | ink 18/255 | ink 18/255 |
| hover (list) | ink 10/255 | ink 10/255 |
| selected (list) | ink 10/255 | ink 7/255 |
| card edge (0.6px) | black 26/255 | white 20/255 |
| brand accent (links/unread) | `#526D28` | `#E0F9AA` |
| control accent | `#0169CC` | `#3386D6` |
| control accent fg | `#0160BD` | `#8CC1F4` |
| focus ring | control accent 217/255 | control accent 217/255 |
| green / red / warning | `#00A240` / `#BA2623` / `#D97706` | `#40C977` / `#FA423E` / `#F5B44A` |

Ink base for alpha washes: light `rgb(13,13,13)`, dark
`rgb(252,252,252)` (`ui.tsx ink()`); note text ink differs
slightly (`#151515`/`#F1F0EA`) — washes use 13/252, text uses
the palette values. `--sidebar-accent` and
`--sidebar-accent-active` both alias
`--color-background-button-secondary-hover`
(`theme.logic.ts:862-863`) — hover and selected fills are the
same token; selection is told apart by text weight/colour and
the keyboard ring, not a stronger fill. **R1 must extract the
resolved value of that token** (run the theme builder or sample
the reference composite above) rather than reuse v2's
hover/selected alphas blindly; v2's numbers got 95.3, the exact
token is how the last points are won. Same for `--ring` /
`--color-border-focus` and the material coats (glass scopes:
sidebar-only / whole-window, opacity sliders, contrast boost —
post-gate, but the `Kit` must be shaped so coats are token
swaps, not view branches).

Type: Geist UI + Geist Mono off macOS (`platform/fonts.ts`:
`.SystemUIFont` → Geist, mono → Geist Mono, advance 0.6em;
macOS keeps SF/Menlo — parity and Windows both use Geist, and
this repo already bundles Geist Regular/Medium/SemiBold/Bold +
GeistMono Regular). Base 14px; weights used in sidebar: 400
labels, 500 view-menu/pending/pill, 600 project/section names,
mention, machine badge. Control scale (`kit/controls.ts`):
radius xs5/sm8/md9/lg11/xl13, heights xs20/sm24/md28/lg32/xl36,
space 2/4/6/8/12/16/20/24/32; sm control = 24px, pad-x 8,
font 12/16, glyph 14. Sidebar icon-buttons are sm with glyph
overridden to 15.

## 5. v2 reuse vs rewrite (per module)

Sizes are lines at audit time. "Reuse" = copy into koko-rune
(adjusting imports), not depend on koko-v2.

| v2 module | Verdict | Why / delta to v1 `b482d8f` |
| --- | --- | --- |
| `koko-core/sidebar/rows.rs` (259) | **Reuse, extend** | `SidebarInput`/`SidebarSignals`/`SidebarRow` shape is right. Add row kinds: `Section` (activity), `Snoozed`, `GoneCopy`, `EmptySpace`; add fields: thread draft pencil, mention count, settle/reopen, machine badge/name, activity project name; delete `CreateCoordinator` row (header action now) unless the frozen-scene decision (§0.1) keeps it for the gate only. `Label` row becomes the §2.3 header state, not a list row. |
| `koko-core/sidebar/build.rs` (418) | **Reuse, extend** | Projects-view assembly matches v1 rules incl. cap/Older/Recents/children. Add: activity-view branch, snoozed split, hide-empty, tag filter, gone copies, empty-space, space filtering. Search-as-filter (`input.search`) is **not** v1 sidebar behaviour (search is the palette) — drop it from the sidebar builder. |
| `koko-core/sidebar/sections.rs` (556) | **Reuse, extend** | Per-project/Recents sections + tree facts (last/rails) match `flatTree`. Same extensions as build; coordinator-row push at `sections.rs:94` goes with the row kind. |
| `koko-core/sidebar/classify.rs` (828) | **Reuse** | Child phase, filter matching, project/thread ordering, relative-time, RFC3339. Add tag matching + snooze ordering (`compareSnoozed`) if not present; verify relative-time copy against v1 `lib/format` (palette "now" vs draft "Now" class of bug). |
| `koko-core/sidebar/attention.rs` (431) | **Reuse, extend** | Glyph priority, attention items, bell kind, in-older, pending badge match v1. Add mention reminders into attention/below-fold; below-fold pill derivation (waiting > unread) is new code on top. |
| `koko-core/sidebar.rs` (164) | **Reuse, extend** | `ThreadWithOrg` decode, `MAX_PROJECT_THREADS=8`, hold/recent constants, filter type. Filter gains `tag`; org overlay must actually be folded by the link (v2 comment admits it currently drops org fields — R1 client must not repeat that). |
| `koko-core/sidebar/tests.rs` (1203, 26 tests) | **Reuse, extend** | Behaviour tests move with the builder; add activity/snoozed/machine/empty-space cases from v1 `sidebar/model.test.ts` + `cursor.test.ts` + `windowRange.test.ts`. |
| `koko-core/shell.rs` (434) | **Reuse** | Phase/banner derivation matches v1 shell states; spinner delay 400ms. R1 adds panel open/width state beside it, not inside it. |
| `koko-ui/tokens.rs` (428) | **Translate** | Values become the Koko `Kit` (§4, §6.2); crate does not come over. Add sidebar-accent, ring, ink-wash helper, material coats. |
| `koko-core/icons.rs` (593) | **Mine** | Glyph inventory is useful; v1 glyphs are `nav/glyphs.ts` + `motion/actionGlyphs.ts` SVG paths. Port the sidebar set (search, bell, new-thread, resume, filter, plus, folder/folder-open, group, coordinator network, chevrons, pin, archive, pencil, status set, laptop, server, worktree, mark-all-read) as Rune `Icon` statics; provider marks (Claude/Codex/…) likewise. Icon fidelity is a known parity cost (v2 log: platform symbols accepted) — real paths are available, use them. |
| `koko-protocol` / `koko-client` | **Reuse per plan §3** | Sidebar needs: projects/threads list + events, archived counts, omitted counts, children, spaces, machines, attention/unread/pending signals, composer drafts. Audit wire shapes against v1 `packages/koko-client` types for the fields §3 reads (coordinator_project_id, parent_thread_id, subagent/delegation, older_at, snooze, tags, machineId, space_id) — v1 wins drift. |
| `apps/koko/data` sidebar glue | **Mine, then delete** | Exact shape emission dies. Hand-written rules inside (settle guards, masking, busy state) extract only where they match v1; the view-model above is the contract, not the data seam. |
| Parity harness (`fakedaemon.py`, `compare.py`, reference PNGs) | **Reuse method + seed, new driver** | §7.2. Reference PNGs are reference-era (§0.1) — re-capture or freeze, don't silently mix. |

New code R1 writes fresh: shell frame (rail/titlebar/card),
sidebar view (header/actions/section row/rows/footer/pill),
`Kit` construction, app state + daemon client hosting on
`task::serve`, persistence (sidebar width, collapsed, order,
filter, view, expanded — v1 keys/semantics), keyboard cursor,
menus for sidebar rows, seeded scenes + compare wiring.

## 6. Rune kit API fit

### 6.1 Dependency shape

`rune-kit` is a facade re-exporting `rune-kit-core`; shell
components are behind feature `shell-layout` (in the default
`studio` bundle; `rune-kit` defaults are `syntax` + `studio`).
For R1, depend on it lean and explicit, same rev as `rune`:

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "82a3204237eab1f7bf89c5acae1ad5564d2e2dcf" }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "82a3204237eab1f7bf89c5acae1ad5564d2e2dcf", default-features = false, features = ["shell-layout", "menu"] }
```

(`menu` for row/filter/view menus; add `markdown`/`syntax` at
R2, not now.) Verify the API below against the pinned rev when
the dependency lands — this audit read the local checkout,
which may be ahead of the pin; any drift is a pin-bump decision,
not a silent float. `rune check` pin alignment applies to both
lines.

### 6.2 `Kit` (tokens)

`Kit { dark, c: Palette, elevation, glyph, ty: Type, radius,
motion, metrics, .. }`, open struct: build via
`Kit { c, radius, ty, ..Kit::neutral(dark) }` or
`Kit::from_palette(PaletteSeed)` then override. Koko needs a
full custom `Kit` from §4 — **not** `themes/opencode`, not
`from_palette` derivation (parity needs exact values). Mapping
notes: `c.bg_deep` ← frame, sidebar surface and content surface
have no exact kit slots (kit assumes flush sidebar on deep bg +
card main) — carry Koko surfaces in a `KitExt` token struct
(`kit.ext::<KokoTokens>()`) rather than abusing palette slots;
`c.hover`/`c.pressed` ← sidebar-accent (same value, §4);
`c.text_base/muted/faint` ← text/secondary/tertiary;
`radius.sm=8` is the row radius (kit rows use `radius.md` —
set `md=8` only if nothing else needs 9, else custom rows);
`ty.ui` must become 14px Geist for sidebar labels (kit default
13) — check blast radius on other kit controls before changing
the shared slot vs `title_style` per row. Metrics overrides
exist for control heights/padding/radii — set sm=24 to match
v1 kit controls.

### 6.3 `SplitView` / `PaneState` / `Toolbar` / `Page`

`SplitView::new(main).sidebar(&state, access, content)
.toolbar(..).titlebar_inset(cx.titlebar_inset())
.frame_inset(8.0).build(&kit)`. App owns `PaneState`
(`new(width).range(min,max)`, `collapsed()`, `set_width`,
`toggle`, `is_open`, `shown_width`, `reset_width`, drag
handling, auto-collapse, peek). Grip: 6px inside the pane edge,
double-click resets, drag below half-min collapses, optional
keyboard tab stop with 8/32 steps. Titlebar band 48px,
draggable, toggle button past traffic lights
(`SidebarToggle`: size/past_lights/edge/gap/in_header/unread/
shortcut/labels). `reduced_motion(bool)`, `pane_motion`,
`sidebar_peek`, `main_min_width`, `on_sidebar_width_change`
(persistence hook), region/grip labels and keys.

Fit vs §1: frame inset ✓ (8), card main ✓, resize/collapse ✓,
width-change callback ✓ (persist `koko.sidebar.width`
equivalent), narrow behaviour via `main_min_width` — but v1's
rule is sidebar-shrinks-to-208-keeping-416-for-dock, not
pane-steps-aside; verify `narrow.rs` semantics or clamp width
ourselves before handing `PaneState` over. Mismatches: 48 vs
46 titlebar (toolbar height is kit-token driven,
`TOOLBAR_HEIGHT=48`, `toolbar_height(&kit)` — check if metrics
can take it to 46; else `titlebar(false)` + our own 46px band),
no rail (rail goes outside `SplitView`, shrinking its width —
then frame inset/card geometry must be rechecked: v1 card
starts at x=52 with no left inset), sidebar flush vs card
segment borders (paint our own 0.6px edges inside the pane
content; radius corners likewise), toggle shortcut/labels
override or `hide_sidebar_toggle()` + titlebar-owned toggle
(v1 toggle lives in the titlebar/rail area — confirm exact
placement from `TitleBar.tsx` during implementation), peek
**off** (not v1). `Page` (full-window) is for settings/
onboarding later, not R1. `WindowTitlebar` is an alternative
band builder if `SplitView`'s band fights the 46px/rail layout.

Fallback if wrapping fights parity: hand-roll the frame
(`row![rail, col![titlebar, card]]`) and use `PaneState` only
as the width/open state machine + grip logic replicated from
`slot.rs` behaviour. Decide with a snap of both against the
reference frame geometry (x=52/308/1272, y=46/812) — the frame
is ~30% of sidebar-scene pixels; getting it exact is the
cheapest parity there is.

### 6.4 `Sidebar` / `SidebarSection` / `SidebarHeader` / `SidebarRow`

`Sidebar::new().inset(6).header_gap(..).header_padding(top,
bottom).header(el).footer(el)` + one body mode:
`.section(SidebarSection)` / `.child(el)` items in a scrolling
list (one Tab stop, selection follows focus, type-ahead,
scroll fade, `role=list`), `.virtual_rows(count, key, build)`
(fixed row height — `row_height(30)`; only near-viewport rows
built), or `.body(el)` (custom bounded body, child owns
scroll/keyboard/ARIA; header/footer keep inset). Footer
padding is fixed `py(8)` — v1 footer is margin 6 + min-height
28; check or put the footer in the body column instead.

Problems for v1 rows: **variable row heights** (28/30/32/40/48/
auto + frame adjustments) vs `virtual_rows` fixed height;
sticky project header is not the kit's sticky section header
(kit sticks the section's own header; v1 pins a copy under the
section-label row and only for the open project scrolled past);
keyboard model differs (kit: selection follows focus, arrows
select; v1: cursor moves without opening, Enter opens, ←/→
fold, F2/`t`/Shift+F10) — kit list focus semantics will fight
this. Options, in order of preference:

1. `Sidebar::body(custom)` with our own virtual list
   (`El::virtual_rows` with per-row heights if the core API
   supports variable pitch — verify in `rune` at the pin; the
   kit wrapper is fixed-height, core may not be), our cursor,
   our sticky header. Kit still provides header/footer slots
   and scroll container discipline. This is the parity-safe
   path.
2. Non-virtual `.child(..)` list for the seeded scene only —
   fails the real-data perf bar (v1 windows tens of thousands
   of rows; plan §1 lists virtual rows as a framework reason).
   Not acceptable as the R1 end state.
3. `SidebarSection` per project — wrong header paint, wrong
   sticky, rows still custom. No.

`SidebarRow` builder: `new(label).icon/avatar/subtitle/detail/
badge/trailing/status(RowStatus::Busy|Attention|Unread|Other)/
selected/depth/height/title_style/subtitle_style/on_select/
on_double_click/on_close/reorder(..)/renaming(..)`. Defaults
that miss v1: label 13px `text_muted` (selected `text_base`),
indent `8 + depth×16` + list inset, gap 6, radius `radius.md`,
selected fill `c.pressed`, status slot 20px with 7px dot /
12px spinner, detail `ty.small` faint, badge pill 16px.
`title_style` + `height(28)` + `status(Other(custom glyph))` +
`trailing(custom)` get a thread row close, but indent, gap,
radius, fills, hover-action swap, tree connectors, frame
outline, and marquee title are not expressible. **Custom row
`El`s; borrow `SidebarRow` only if a plain row (disclosure,
recents) matches after `Kit` tuning — measure, don't assume.**
`renaming(..)` (TextEdit + commit/cancel, Escape cancels) and
`reorder(..)`/`Reorder` (spring drag, Escape/outside cancel,
drop callback) are genuinely useful primitives even inside
custom rows — project-block reorder is block-shaped, not
row-shaped, so expect to adapt `Reorder` state rather than
attach it per row. `RowStatus` vocabulary (Busy/Attention/
Unread) is poorer than v1's glyph priority (§2.6) — custom
glyphs regardless.

### 6.5 Supporting kit pieces R1 touches

`IconButton` (sm 24px — set metrics/glyph 15), `Menu`/
`context_menu` (view/filter/bell/row menus; checkbox/radio
items, submenu, viewport clamp), `Tooltip` (sidebar tooltips
are bottom/right sided with shortcut keys), `Kbd`-equivalent
check for ⌘N, `Spinner` (connecting/banner; working glyph is
MatrixLoader, custom), `Toast` (rename failure), `Dialog`
(add-project flow — may trail gate), `root(body, layer)`
overlay mounting. Accessibility: kit rows/list carry roles;
custom rows must set role/label/expanded/selected themselves
(v1 aria labels are in `rows.tsx` — port them).

## 7. Seeded scene + parity gate

### 7.1 Decide the reference first

Per §0.1: either (a) re-capture `selected-{light,dark}` (and
the rest of the sidebar set: populated, failed, collapsed,
search, min/max, hover) from v1 at `b482d8f` with the same
seed, then gate R1 against those; or (b) freeze the scene to
the reference era (Create-coordinator rows, old header) for
the gate and port `b482d8f` behaviour behind it — two layouts
to maintain, and the gate then proves the wrong thing.
**(a) is the recommendation.** Until decided, implement
`b482d8f` and report the score against the old PNG as
"reference-era delta included", never as the gate number.

### 7.2 Seed data (exact, from `fakedaemon.py` sidebar profile)

Scene: 1280×820, Solid material, Geist, sidebar width 256
(default, nothing persisted), Projects view, no filter, bell
dot showing, selected thread "Fix the flaky checkout test"
(Exact harness clicked 180,374; Rune scene sets selection
directly). Content side shows that thread's empty state +
composer — R1 gate is the sidebar surface, but the reference
frame includes titlebar/rail/content, so the scene must paint
the whole frame (content can be the R0 placeholder only if the
score is computed on the sidebar crop; full-frame ≥95.4 needs
the empty-thread content too — state which in the gate
report; plan §4 says "sidebar ≥95% seeded", Exact's 95.35/
95.28 was full-frame `compare.py` on `selected-*`).

Projects (order as listed): Alpha Service `/seed/alpha`,
Beta Mobile `/seed/beta`, Gamma Experiments With A Long
Project Name `/seed/gamma` (truncation case). All `is_git`,
created/updated 2026-12-09T00:00:00Z.

Threads (provider claude-code/default unless noted; order =
pinned, then updated_at, then last_seq desc):

| Project | Title | Status | Pinned | Seq |
| --- | --- | --- | --- | --- |
| alpha | Investigate p99 latency | idle | **yes** | 30 |
| alpha | Add retry backoff to the payment webhook handler and cover it with tests | idle | no | 29 |
| alpha | Fix the flaky checkout test | idle | no | 28 |
| beta | Turn that will fail without a provider | **failed** | no | 24 |
| beta | Offline queue for uploads | idle | no | 23 |
| beta | Crash on rotation in the photo picker | idle | no | 22 |
| gamma | Spike: on-device summarization | idle | no | 21 |
| gamma | Prototype the new onboarding flow | idle | no | 20 |
| free | Brainstorm names for the release | idle | no | 19 (updated 12:02) |
| free | Quick question about lifetimes | idle | no | 18 (updated 12:01) |

Plus: archived counts `{alpha: 1}` (Archived row under Alpha),
activity `[]`, head_seq 100, no approval/streaming/transcript
fixture threads (sidebar profile excludes them so Recents fits
the 820px frame), thread ids `01a2583e-0000-7000-8000-%012d`,
free-chat project id `00000000-0000-0000-0000-000000000001`.
Clock: seed timestamps are 2026-12-09; relative-time labels
must be pinned by the scene clock (reference shows no times
on project rows; Recents likewise) — set scene `now` so no
row crosses an Older/snooze boundary. Machine state: single
local machine "This computer", connected (green dot), no
remotes, footer quiet. Bell: failed thread ⇒ red dot.
No drafts, no unread, no mentions, nothing collapsed,
Recents open, no coordinator anywhere (reference era: Create
coordinator rows ×3; `b482d8f`: header hover actions only,
nothing painted at rest).

Additional scenes to stand up with the same seed (manifest
parity set): populated (draft selected), failed (Beta failed
thread selected), project-collapsed, sidebar-min (208),
sidebar-max (480), hover (real host only in Exact; Rune
`Runtime` scripted pointer can do it headless — new
capability, use it), activity view, empty (0 projects/0
threads, from shell set). Each light + dark.

### 7.3 Scoring

`-- --snap out.png --scene sidebar-selected` (+`-dark`) on
Linux CI, `compare.py` Δ8/255 vs reference, per-surface
report, no inflation. Determinism checks: fixed clock, no
animation mid-flight (settle frames / reduced motion in
scene), Geist from bundled assets, scale 1.0. Fail the job
visibly if the scene didn't reach seeded state (Exact harness
greps fakedaemon logs; Rune equivalent: assert selected id +
row count in a `Runtime` test beside the snap).

## 8. Implementation checklist (R1)

Order is dependency order; each slice lands with tests and,
where it paints, a snap.

**Spine**
- [ ] Add `rune-kit` dep (§6.1), same rev; `rune check`/pin
      script covers both lines; verify shell API at the pin
      vs this audit; cargo-deny on the new graph.
- [ ] Reference decision (§7.1) recorded; re-capture if (a).
- [ ] App state skeleton: connection, projects/threads/
      children/spaces/machines, selection/draft, collapsed/
      show-all/older/snoozed/expanded, project order, filter,
      view, unread/attention/pending/mentions, composer
      drafts, sidebar width/open, cursor. Persistence with
      v1 semantics (width 208–480 clamp + narrow shrink §1).
- [ ] Daemon client on `rune::task::serve`: discovery
      (`KOKO_URL`/`KOKO_TOKEN`/token file), connect/auth,
      lists + event fold (incl. org overlay — §5), backoff,
      connection/banner states from `shell.rs`. No placebo
      controls: anything painted either works or is absent.
- [ ] Extract resolved `--sidebar-accent(-active)`, `--ring`,
      material coats from the v1 theme builder; record in
      docs next to the pin.

**Kit + frame**
- [ ] Koko `Kit` light/dark from §4 (+ `KitExt` surfaces);
      Geist families registered; type scale 14 base.
- [ ] Shell frame: titlebar 46 (app menu, nav actions, thread
      title slot, window controls per OS), rail 52 (destinations,
      settings, usage slot), card radius 12/inset 8/0.6px edges,
      sidebar pane 256/208/480 + grip 16/2px + drawer slide,
      narrow shrink. SplitView-wrapped or hand-rolled per
      §6.3 snap test. Frame geometry asserted in `Runtime`
      test (rects at 1280×820).
- [ ] Connection surfaces in-frame: connecting (400ms spinner
      delay), unavailable, reconnecting/failed banner pill.

**Sidebar**
- [ ] Port view-model (§5) with extensions + tests; row
      heights/frame facts computed in the model (virtual list
      needs them without building rows).
- [ ] Header row: machine filter (single + multi + menu),
      search button, bell + dot + attention toggle/menu.
- [ ] Primary actions: New chat (+draft pencil, ⌘N on hover),
      Resume session; active/hover/focus fills, press state.
- [ ] Section row: view menu, space name, filter summary,
      mark-all-read, filter menu, add project, sticky header.
- [ ] Virtual row list: variable heights, stable keys,
      leases (focus/rename/menu), sticky tracking, below-fold
      pill, end spacer, scroll anchoring on disclosure/space
      switch, visible-row prefetch hook (≤6, 2 at a time).
- [ ] Rows: project header (card outline, marks incl.
      favicon, actions, rename, menu, drag reorder, file
      drop), thread (provider mark, marquee title, tags,
      mention, pending word, time, status glyph, hover
      actions, menu, settle/reopen, snooze), child (tree
      connectors, phase, result), disclosures, recents,
      message/empty-space/gone-copy/no-threads.
- [ ] Activity view: sections, two-line rows, settle/reopen.
- [ ] Keyboard cursor (§2.6) + region ring + aria roles/
      labels; type-ahead is kit behaviour v1 doesn't have —
      do not inherit it accidentally.
- [ ] Machines footer.
- [ ] Motion: drawer, disclosure, hover reveal, glyph swap,
      arrival rise, chevron — resting layout identical with
      motion off; Reduce Motion honoured.

**Gate**
- [ ] Seeded scenes (§7.2) light/dark + companion scenes;
      CI snap job + `compare.py` scoring; sidebar ≥95.4
      full-frame (or stated crop) both themes.
- [ ] Windows exe artifact from the same commit (R0 pipeline);
      unsigned + kokod-required stated in one line.
- [ ] Report: per-scene %, reference era used, what is
      stubbed/absent by name. No release-ready claim.

## 9. Open questions / risks

1. Reference re-capture (§7.1) — needs a v1-at-`b482d8f`
   capture run (headless Linux route exists from M1) or an
   explicit freeze decision.
2. Core `El::virtual_rows` variable-height support at the pin
   (§6.4) — if fixed-pitch only, the custom list needs its
   own windowing on `Live`/scroll primitives; budget for it.
3. `SplitView` titlebar 48→46 and rail-outside geometry
   (§6.3) — snap test decides wrap vs hand-roll.
4. Kit `ty.ui` 13→14 blast radius (§6.2).
5. Glass materials (sidebar/window scopes, opacity, contrast
   boost) are post-gate; Solid is the parity condition and
   the Windows default story needs confirming before R5.
6. macOS font divergence (SF/Menlo in v1 vs Geist in Rune
   build) — parity is Geist; macOS fidelity is a later,
   explicit decision.
7. Local rune-checkout may be ahead of the pin (§6.1) —
   re-verify shell API names when the dep lands.
