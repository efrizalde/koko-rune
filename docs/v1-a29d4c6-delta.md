# v1 delta audit: 7d6028d -> a29d4c6 (v0.5.1 -> v0.5.2+3)

Lane r54 DELTA-DESKTOP audit, 2026-12-28. Method: GitHub
compare API (paged, 4 pages) + full compare diff read as
text (493 files) + per-commit diffs for the feature
commits; v1 code not run or built locally (CI only).
Koko main re-verified at lane start:
`a29d4c69c679027fd5a746fcc98b6c1097970745` =
`[desktop] feat(composer): insert a skill's instructions
as editable text (#2112)`, 360 commits past
`7d6028db3a54f758dffb2b936c56197fc121367b`.
Net diff: 493 files, +26,103 / -1,794. Desktop
(`apps/gpuix`): 352 files, +20,517 / -1,372, 153 added.
Rest: daemon 55, mobile 25, store 15, client 14,
protocol 14, drivers 6, root/CI/docs 12.
Commit shape: 108 merge-subject + 252 non-merge;
first-parent is 86 (83 PR merges + 3 squashes,
PRs #2050-#2146). `[desktop]`-tagged: 208, of which
146 are `(accessibility)` scope. This is mostly a
spoken-results train plus one release's worth of
features; it is not a visual redesign.

Current rune state audited against: origin/main
`ed716f2`, pin/refs/bundled kokod `7d6028d`,
`APP_VERSION` 0.5.1 (`src/whats_new.rs`), parity
96.4069 mean / 96.0898 per-image vs `7d6028d` refs
(48 frames, 18 surfaces, `docs/report-r53-measure.md`).
Every number below is stale vs `a29d4c6` until refs
recapture; do not quote 96.4069 as vs latest.

Slices are ordered by parity/behavior impact, not
by commit order. Each slice is a lane-sized unit;
claim in `docs/port-map.md` before starting (AGENTS).

## Slice 1 — Pin, version, release history, refs (blocks all measurement)

- Version bump `0503573` (PR #2145): workspace
  `Cargo.toml`, mobile `app.json`/`package.json`
  0.5.1 -> 0.5.2. Desktop release history gains the
  0.5.2 entry (Stable, 2026-12-27, "across 82
  updates", 82 PR links, `releaseHistory.json`
  +336/-0). Port verbatim into
  `assets/release-history.json`; `APP_VERSION`
  0.5.1 -> 0.5.2; What's-new date/copy follows.
- The tip is 3 squashes past the bump and they are
  NOT in the 0.5.2 history entry: #2146 onboarding
  sidebar view (`61bae82`), #2117 attachment budget
  (`22b8300`), #2112 skill insert-as-text
  (`a29d4c6`). Do not invent history entries for
  them; v1 at `a29d4c6` ships them unlisted.
- Pin chase owed whole: `KOKOD_PIN`
  (`src/bundle.rs:56`), ci.yml checkout ref,
  `docs/bundled-kokod.md`, refs workflows +
  `tools/refs/` harness retarget, seed version.
  Bundled kokod becomes the `a29d4c6` daemon, which
  is what makes slices 3/6/8 reachable at all
  (clone/storage/recap are daemon-backed).
- Refs recapture at `a29d4c6` (48 frames) before
  any parity claim. Expected movers are slice 2;
  everything else should diff ~0px in seeded
  scenes, and any frame that moves unexpectedly is
  a finding, not noise.

## Slice 2 — Seeded-visible defaults and chrome (parity movers)

These change resting paint in existing surfaces;
each one invalidates its `7d6028d` ref frame.

- Details panel: Git actions row now starts hidden
  (`76205cc`, PR #2109). `defaults` gains
  `gitActions: true` beside `usage`/`machineLoad`;
  `resolveHidden` = defaults overridden by every
  row the saved layout names, so a layout saved
  before the change (no gitActions choice) takes
  the new default, a saved choice either way wins.
  Hidden row also stops the `git stash list` call.
  Pull-request row offers create from its own menu
  so the path is not stranded. Dock/details seeded
  frames move if the row was painted.
- Sidebar rows: one trailing label, never squeezed
  out by a long title — title truncates first
  (`5360834` + `211ab78`, PR #2131 train). Recap
  line (slice 6) rides the same slot at 11px,
  `maxWidth 60%`. Sidebar/projects/transcript
  frames move wherever a trailing label painted.
- Pals section header: folded section keeps hidden
  Pal state on the header (`6548cf1`/`6a2a21a`,
  landed `8f0659c`, PRs #1880/#2126); section
  toggle hit area is now the full 28px header
  (was 22px), extends 6px left without moving the
  title, hover/press fill, chevron muted 0.48 ->
  0.65 (text on hover). Verify in refs whether
  the 28px header shifts rows below it.
- Queued composer rows: actions hidden at rest,
  labelled Steer on hover/focus (`0bd4050`,
  PR #2137). Steer icon 14 -> 13px at 0.7 opacity,
  label "Steer now" kept; paused rows and
  non-steerable turns keep plain hover reveal.
  Composer frames with seeded queued rows move.
- Pal composer: Stop animates into Send on a
  single action button (`37e6670`, PR #2142);
  `ComposerSubmit` exported, pal send forces
  `steering=false`. Pals/composer frames move
  where both buttons painted.
- Transcript turn timestamp: `nowrap` +
  `flexShrink 0`, stays on one line (`8f49d51`).
  Transcript frames move only where it wrapped.
- Onboarding Look & Feel (`b4a118f` PR #2144 +
  `61bae82` PR #2146, `StyleScene.tsx` +103/-32):
  preview now draws the real composer shapes
  (ComposerJoint/EditorTop/EditorBottom at ~80%,
  real glyphs/marks, per-shape attached/flat/
  legacy) instead of placeholder pills; new
  "Sidebar view" segmented row (Projects/Activity,
  testId `onboarding-sidebar-view`) above Composer
  in Workbench comfort, writes `nav.sidebarView`
  directly; live preview header/rows switch
  PROJECTS/koko/toco-app-v2 <-> ACTIVITY/Working/
  Settled. Onboarding frames (96.5950) move;
  this is the largest single seeded repaint.
- Menus gain items (paint only when open): add-
  project menu gains clone entry (slice 3), sidebar
  filter menu gains "Group by worktree" checkbox
  (slice 6). Seeded frames with those menus open
  move; resting frames do not.
- Small visible a11y side-effects from slice 5:
  cancel-link focus ring (`1ea5f46`), locked
  avatar-picker controls dimmed (`a6ad9e5`),
  held-message headline kept on one narrow line
  (`d3b355b`), busy buttons can silence their
  spinner label (`busyLabel`, kit Button/Spinner/
  Working `live` flags). Resting seeded paint
  should not move; hover/focus/busy states do.

## Slice 3 — New RPC-backed surfaces (clone, storage worktrees, usage profile)

None of these exist in rune today (grep: no
`projects.clone`, no `storage.worktrees`, no
UsageProfile, no group-by-worktree).

- Clone a repository into a new project
  (`d7a76ca` protocol + `78e4fb4` feature flag +
  `a2e8248` desktop/mobile, PRs #2133/#2134).
  New dialog `dialogs/CloneProject.tsx` (+117),
  add-project menu item gated on daemon feature
  `projects.clone.v1` (clients hide the entry
  without it), own glyph `cloneRepository`.
  RPC: `projects.clone.start` (url, optional
  path/name/space_id, shallow; answers at once,
  clone runs in background), `.list`, `.cancel`
  (partial folder removed, stays listed
  cancelled), `.retry` (same folder, optional
  shallow), `.dismiss` (finished only; running
  refused). Status `cloning|failed|done` +
  progress/problem/project_id, kept in memory
  until dismissed or daemon restart. Daemon side
  ships in bundled kokod; rune owes dialog, menu,
  progress/cancel/retry/dismiss states, spoken
  results. New seeded scene owed (dialog open,
  cloning, failed) — no existing frame covers it.
- Storage worktrees (`d2853d9` daemon + `87fd6fb`
  desktop, PRs #2135/#2136). New
  `settings/StorageWorktrees.tsx` (+135) section
  in Settings > Storage, gated on
  `storage.worktrees.v1`. RPC `storage.worktrees`
  (optional project_id) lists every Koko-managed
  thread worktree: path, project, branch, health
  (`safe|in_use|dirty|unmerged|ignored_files|new|
  missing|blocked`), reasons, thread refs,
  estimated/build-output bytes, created_at.
  `storage.worktrees.free` removes listed paths
  that are still safe, rechecked just before
  removal; any other path refused; result splits
  removed vs kept-with-reason. Rune owes section,
  health copy, bulk free-up confirm + kept
  reasons. Settings seeded frames move only if
  the section paints in the seeded Storage scene;
  add a seeded scene with worktrees present.
- Usage profile (`37015bf`, PR #2138):
  `usage/UsageProfile.tsx` (+104) +
  `usage/profile.ts` (+127) appended as a
  `profile` section on the Usage page: highlight
  tiles (most-worked project/provider/model with
  share of turns) and a 26-week tokens-by-day
  calendar (11px cells, Mon/Wed/Fri labels, 0-4
  green levels, per-day aria summary incl.
  unknown/unmeasured handling, caption). Data is
  existing usage rows; no new RPC. Usage note copy
  also gains cache-write/fast-tier sentences
  (slice 8). Live-data surface: seeded usage
  scene needs seeded rows or it paints empty —
  decide seed vs new scene at recapture.

## Slice 4 — Composer and image behavior

- Skill insert-as-text (`1b93085` + `74e300c` +
  `166f9a9`, squashed `a29d4c6` PR #2112):
  attached skill rows gain an insert-as-text hint;
  choosing it inserts the skill's instructions as
  editable draft text (`composer/skillText.ts`
  +26, tests +32; `Completion.tsx` +56). Refused
  when typing has extended the trigger past the
  skill token. Sending while skill text is still
  loading is blocked with feedback "The skill
  text is still loading. Send once it is in the
  draft." Composer frames move only with an
  attached skill row seeded.
- Image markup crop frame + attach region
  (`7c28740`..`d461abd` PR #1775, landed
  `6d98afc`/`eb1a656`/`fbd5dcc` PR #2125):
  new `crop` markup tool (disabled until a mark
  exists, label "Crop frame, add a mark first"),
  draggable frame corners + move-inside in image
  pixels, hint "Drag corners to resize, drag
  inside to move", frame kept interior-clear with
  corner cursors, adjusted frame persists in the
  preview. "Attach region" button beside Copy
  region attaches `marked-region.png` to the
  composer at the cursor for that pane's chat
  (`composer/imageTarget.ts`), toast "Marked
  region attached" with crop origin; failure
  toast points at copy/paste. Markup toolbar now
  wraps inside the preview bar instead of
  overflowing narrow windows. Image-viewer seeded
  scene owed for crop tool + attach button.
- Attachment budget + borrowed pins (`155c9d9`
  squashed `22b8300` PR #2117; `d850731` +
  `81c192d` PR #2064): client settles the
  attachment budget and refuses oversized files
  up front; borrowed draft uploads are pinned
  against reclaim (`assets.pin` RPC, client
  `BorrowedPins` keyed machine:asset, retry after
  reconnect). Behavior only; refusal copy is the
  visible surface.
- Secret queue (`SecretCatch.tsx` +57/-27,
  `composer/secretQueue.ts` +184): held-secret
  stores become a cross-composer queue with
  identity pinned per machine/workspace; Escape
  and store settle are guarded (slice 5 claims).
- Remote new chat queues when its machine drops
  mid-create (`a5dfc3c`, PR #2124): the open page
  turns to waiting via the machine outbox; failed
  queue write shows "This chat could not start"
  with message kept + Retry instead of bouncing
  the person back. Held-create tests +54.

## Slice 5 — Spoken-results train (largest behavior delta, zero resting pixels)

146 desktop `(accessibility)` commits; 122 new
spoken/announcer files (+11,427 lines before
wiring; 67 non-test modules), wiring edits across
~100 existing desktop files. Rune already has the
previous wave in `src/spoken.rs` (2,144 lines,
9f61367 delta, partly wired); this is the second
wave and it is bigger. Pattern per surface: a
pure `*Spoken.ts` line-builder + tests, a
zero-size polite live region, and — the part that
is not copy — claim/identity semantics so a
result is spoken once across panes, survives
unmount/move, is scoped to its machine/thread/
operation, and busy dialogs lock dismissal and
edits until settled. Port the semantics, not just
the sentences; v1 tests are the record.

Surfaces, grouped (PRs #2050-#2118 train):

- Requests/cards (`src/requests` +6,471 lines,
  54 files — the core): approval, permission,
  prompt request, provision, schedule proposal,
  secret request, plan strip, visual answer,
  held messages, question/answer deadlines
  (shell-level `DeadlineAnnouncer`), expired
  answers. Claim-once per press, phase preserved
  across panes, cancel re-offered after failure,
  host-key card state kept when a pane leaves.
- Dialogs/sheets: Usage dialogs, terminal sheet,
  merge branch, Space editor + delete space, Pal
  group dialogs, New Pal, Delete Pal, Describe
  Pal, avatar picker, add-machine + machine
  picker, hand-off, crash offer, close guard,
  settings recovery, password prompt.
- Composer/transcript: paste notice (large paste),
  secret catch/store, armed machine switch,
  locked composer bar, attachment preview,
  sign-in chip, message pin (`MessagePinAnnouncer`),
  outside-file dialog, Fix-with-agent, move bar
  (`MoveBarAnnouncer`, daemon `threads.move`
  abandon pinned to operation_id, slice 8).
- Shell/panes: zoom/interface-size readout, port
  forward, preview recording (`RecordAnnouncer`),
  memory warning, harness updates, shared
  instructions offer, account offer, Notes pane,
  thread note, Tidy notes, Coordinator card,
  side question, archived bar restore, settled
  work stop, expired/locked bars.
- Locks that change behavior beyond speech: Usage
  dialogs lock while actions run and gate edits
  until data loads (with load recovery), busy
  dialog dismissal declined before exit, Space
  icon picks lock while busy, schedule decision
  locked across revisions, landed prompt answers
  stay locked.

Seeded implication: announcers are zero-size/
opacity-0, so no seeded frame should move from
this slice alone. Verify at recapture; a moved
frame here means a lock/dim/focus side-effect
(slice 2 tail), which is then owed as paint.

## Slice 6 — Sidebar, attention, spaces, schedules behavior

- Group threads by worktree (`4fd73d1`, PR #2139):
  persisted nav `groupByWorktree` (default off)
  + `worktreeFolded` map kept across restarts.
  Main checkout keeps the usual list/limit; each
  worktree follows as a 28px cluster row (branch
  label, "1 chat"/"N chats", worktree glyph 13px,
  aria expanded/collapsed), keyboard fold/unfold,
  the open chat's cluster stays open so reveal
  never lands on a hidden row. `sidebar/
  worktreeGroups.ts` +54. Sidebar frames move
  only with the toggle on; add a grouped seeded
  scene.
- Attention recap (`32c350f` daemon + rows,
  PR #2131): daemon builds a deterministic
  `TurnRecap` per thread (outcome
  completed|waiting|failed|stopped, files_changed
  from checkpoint or absent-never-zero,
  duration_ms, at), cleared when a new turn
  starts, written only by `thread_set_recap`.
  Sidebar shows the recap line only while the
  thread needs attention (unseen/failed/waiting),
  suppressed when badge/snoozed/problem/running
  already speaks; aria-label carries recap +
  snooze, status word deduped. Rune owes recap
  parse + row logic; daemon ships in kokod.
- Spaces: deleting a space keeps the reader's
  space, deliberate switch after delete preserved
  (`08c5d2f`, `65d0e1a`); delete-space spoken
  progress in slice 5.
- Schedules: finished one-time schedules clean
  themselves up after a grace period
  (`bf2ef7e`/`54b5c65`/`9c34e4b`, PR #2121) —
  `cleanup_at` persisted when first eligible,
  cleared on edit/run/pause; desktop shows
  "Done · removed <date>" and a cleanup note
  ("Removed on <date> … Its threads and files
  are kept."). Agent-proposed schedules can ask
  for `steer_or_start` delivery (continue-policy
  only, joins the running turn when safe, queues
  otherwise; a revision asking to steer needs
  re-approval) — daemon/tool side, desktop owes
  proposal-review copy only. Schedules seeded
  frame moves only with a cleanup_at row seeded.
- Pulls: rename-in-place for GitLab authors and
  on Bitbucket (`b892c99`, PR #2110, daemon);
  forge naming in empty/row copy is mobile
  (`171485b`). Desktop pulls surface unchanged
  except through daemon capability.
- Harness updates: store rewritten
  `store.ts` -> `store.tsx` (+215/-115, the only
  deleted desktop file) with spoken summary
  ownership mirrored (slice 5).

## Slice 7 — Startup recovery, settings skeletons

- Startup recovery screen (`157f5f5` + `8f49d51`
  tail, PR #2140): when the background service
  can't start, a 480px card (`startup-failed`)
  with the plain error, raw error behind a
  details toggle, and ways out that need no
  daemon: Quit, Copy diagnostics, Get <older>
  (release page), Try again, Update to <newer>
  when an update exists (primary). `shell/
  startupRecovery.ts` +64. New surface; seeded
  scene owed (failure state is not in the 48).
  Rune's bundled-kokod auto-start failure path is
  where this lands; copy must name KokoRune's own
  data dir, never v1's.
- Settings loading skeletons (`2f0c735` +
  `6268e77`, PR #2106): `settings/skeletons.tsx`
  (+546) layout-matched skeleton bars across
  settings sections (About, Accounts, Computer,
  Diagnostics, InstalledAgents, Integrations,
  Memory, Notifications, PairedDevices, Projects,
  Storage, Tools, Plugins, SavedMemories), capped
  beside row actions; Storage values show inline
  skeletons while loading and `-` (not `…`/
  "Reading sizes…") when unknown. Loading-state
  paint only; seeded settings frames move only
  if captured mid-load — recapture must settle
  loads first, then add one skeleton scene.

## Slice 8 — Transcript/perf (Blood WASM) and daemon/protocol tail

- Perf train (13 `perf` commits, PRs #2057/#2091/
  #2103): Blood WASM transcript/viewport modules
  (`blood/transcript`, `blood/viewport`, new
  .wasm blobs), streamed-Markdown resume, offscreen
  work trimmed, work-page prefetch kept through
  scroll reversals, trailing pages released,
  tool-panel layout simplified, find jumps via
  `answerMatch`, store find skips impossible
  matches, gpuix scroll work trimmed, terminal
  UTF-8 decoding, theme palette import reuses
  Blood PNG filters. Rune does not port WASM;
  owed is behavior parity where perf changed
  semantics: no blank gaps scrolling back fast
  (`83f4173`), tool-result choices survive page
  unmount (`2d4d13b`), expanded
  work sustained-scroll measure exists in v1
  tests. Tool layout simplification may move
  transcript frames — recapture decides.
- Protocol is additive; `PROTOCOL_VERSION` stays
  1. New methods: `assets.pin`,
  `storage.worktrees`, `storage.worktrees.free`,
  `projects.clone.start/list/cancel/retry/
  dismiss`. Changed params, all optional:
  `threads.interrupt` gains `seen_through`
  (daemon refuses a stop sent before a clear from
  another device; desktop/mobile send
  `last_seq`), move-abandon gains `operation_id`
  + `stale` outcome. New model fields:
  thread `recap`, schedule `cleanup_at`, usage
  `fast` flag. Feature flags in `daemon.info`:
  `projects.clone.v1`, `storage.worktrees.v1`.
  Existing rune RPC keeps working against an
  `a29d4c6` kokod; unknown fields must not break
  parsing (recap/cleanup_at/fast especially).
- Usage accounting (daemon, PR #2129): one-hour
  cache writes and fast speed tier recorded;
  desktop note copy in slice 3. Muse provider
  review fixes (PR #2054, drivers +273/-70) ship
  inside bundled kokod; the desktop Muse tail
  from `docs/v1-7d6028d-delta.md` (Settings >
  Agents section, onboarding tile, mark raster)
  is still owed and unchanged by this delta.
- Checkpoint rewind keeps force-added ignored
  files (`3a6f1b8`, PR #2130); clone cleanup for
  shutdown-interrupted clones (`daddfe8`,
  PR #2132). Daemon-only, ride the pin.

## Seeded-scene implications (48 frames, 18 surfaces)

- Recapture all 48 at `a29d4c6`; do not reuse
  `7d6028d` refs for any surface. Expected movers:
  onboarding (preview + sidebar-view row, biggest),
  dock/details (Git actions hidden), sidebar/
  projects (trailing label, Pal header), composer
  (queued actions at rest, Pal single button),
  transcript (timestamp nowrap, tool layout),
  settings-* (only if mid-load; settle first),
  schedules/requests/machines/palette/picker/
  terminal/find/tasks (no resting change expected
  — spoken announcers are invisible, locks are
  state-only). A mover in the last group is a
  finding to explain before re-measuring.
- New scenes owed beyond the 48: clone dialog
  (open/cloning/failed), storage worktrees
  section populated, usage profile populated,
  startup-failed card, settings skeleton loading,
  image markup crop tool + attach region,
  sidebar grouped-by-worktree, composer attached
  skill row with insert hint. Until seeded, these
  surfaces have no parity number — say so, don't
  fold them into the 18-surface mean.
- Seed data: recap/cleanup_at/grouped rows only
  paint with the new fields present; fakedaemon
  seed must grow them deliberately or the frames
  silently test the old paint. Version seed moves
  to 0.5.2 with slice 1 (What's-new/settings
  frames).

## Not desktop / not owed

Mobile (25 files: clone form, pulls forge copy,
composer single-button mirror, diff mixed-quote
recheck), daemon/store/drivers internals, CI
addon hand-back (`43b4253`), gitleaks keyboard-
chord ignore, native fork pin docs (`7bc5e1f`).
They ride the bundled-kokod pin; no rune desktop
work beyond the RPC surfaces named above.
