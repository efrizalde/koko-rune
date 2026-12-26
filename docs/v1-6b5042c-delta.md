# v1 delta audit: 3a8730e (v0.4.6) -> 6b5042c (v0.5.0)

Lane r35, 2026-12-26. Audit only; no port code in this branch.
Method: `gh` compare + recursive tree diff + reading v1 source text
at both revs via the GitHub API. v1 code was not run or built
locally (CI only, per Grope's standing direction). A parallel
`feat/pin-6b5042c` branch already exists; reconcile this audit
with that lane rather than duplicating its pin bump.

## Shape of the delta

- 305 commits, 492 files changed, +50,565 / -2,099 lines.
- 173 files added, 319 modified, **0 removed**.
- Added: 70 `apps/gpuix`, 61 `crates/koko-daemon`, 24
  `apps/mobile`, 10 `packages/koko-client`, 5
  `crates/koko-protocol`, 3 `third_party/pals-upstream`.
- One PR dominates: #1859 "Koko Pals" (#248), a whole new
  product surface across daemon, protocol, desktop, and mobile.
  Everything else is ~80 small PRs (#1782-#1867): settle/archive
  lifecycle, rebindable shortcuts, Plan/Debug interaction modes,
  Grok Build provider unification, prompt/thread links, notes,
  side-chat, group-sync/worktree reliability, security/release.
- CHANGELOG 0.5.0 summary names exactly those themes; it is a
  reliable checklist for the non-Pals tail.

Parity consequence up front: every number measured against
3a8730e refs (last: 96.3048% mean / 95.9925% per-image, 48
frames, unmerged `feat/refs-r34`) is **old-pin** the moment the
pin moves. The sidebar and settings scenes change shape even
with no Pals created (see below), so the mean will drop on
recapture before any port slice lands. That drop is the honest
new baseline, not a regression.

## User-visible surface changes, grouped

### Pals sidebar / grid

- New `apps/gpuix/src/pals/` module (~30 files). `Sidebar.tsx`
  mounts `<PalsSection />` above the thread list and filters
  Pal-owned threads out of the ordinary chat list and the
  space bell (`usePals().threadIds`): a Pal's threads list
  under the Pal, never as ordinary chats.
- `PalsSection.tsx`: responsive 4-column card grid, pinned
  first then by last activity, state-ringed avatar + name per
  card, 8 cards before "Show more", drag reorder
  (`palReorder.tsx`, `palOrder.ts`), one shared menu from
  right-click / Shift+F10 / corner overflow (open, settings,
  pin/hide, duplicate, delete, export/move items), hidden Pals
  revealed from section options, empty state line.
- Multi-computer shape (`transfer/ComputerPals.tsx`): computer
  filter shown only while another computer publishes Pals (dot
  = a Pal there waits on you), remote Pals listed in the same
  order with last-activity times. This rides the existing
  machines/network surface; it is not local-only.
- Bundled preset avatars ship as assets (`assets/pals/*.jpg`,
  `riri.webp`); `PalAvatar.tsx` + `AvatarPicker.tsx` +
  `squarePng.ts` handle emoji/image avatars and square-crop.

### Group conversations

- `GroupsSection.tsx`: "Groups" area under the Pals, one row
  per group, up to 3 stacked member avatars, talking dot, menu
  (open/settings/delete), empty line "Chat with several Pals
  at once". Hidden entirely when the daemon does not support
  groups (`supported !== true` renders nothing) — the
  unsupported-daemon state is part of the surface.
- `CreateGroup.tsx`: name, 1-6 Pals in pick order (= answer
  order), who answers an unmentioned message; delete confirm.
- `GroupChat.tsx` (~978 lines): main-stage page like a 1:1 Pal
  chat — floating member-avatar cluster + frosted name/status
  chip, centered timeline with per-Pal portrait/name, floating
  composer with @mention autocomplete and "Split work", group
  Settings in an inset sheet, Group Details in the right
  sidebar. `App.tsx` routes an open group ahead of the thread
  page.
- Conversation settings (`conversations/ConversationSettings.tsx`):
  organizer Pal who splits requests into a plan, whether plan
  steps auto-start, "Keep talking" rounds. Plan card +
  attachments components under `pals/conversations/`.

### Pal detail / settings

- `PalDetailPane.tsx` (~1,575 lines, the single biggest new UI
  file): right-sidebar detail with 4 hairline-underlined text
  tabs — Work (`activity`: Active/Routines/Tasks counts, child
  threads), Safety (`approvals`: approval categories/items),
  Mind (`identity`: personality/memory entry points), Device
  (`computer`: computer/browser capability status, some of it
  explicitly "on the Koko backlog" copy — port the copy, not a
  fake feature).
- `PalSettings.tsx` (~671 lines): two-pane settings drawer,
  header status pills that jump to sections, left rail:
  Profile, Personality, About you, Memory, Model, Capabilities,
  Chat apps, Advanced, Lifecycle. Saves on its own (no Save
  button). `PalModelControl.tsx`: explicit model required,
  never falls back to the default agent.
- 1:1 chat dressing: `PalChatHero.tsx` (floating avatar +
  frosted name/status chip over the transcript; empty-chat
  welcome with starter prompts; no-model gate copy),
  `PalHeader.tsx`, `PalTitleActions.tsx`, `PalDeskStrip.tsx`
  ("Pal's Desk" live background-tasks pill above the composer,
  expands to 4 threads), `PalTurnCards.tsx`, `Receipts.tsx`
  ("Remembered: <title>", "Read N memories", "Learned skill:
  <name>" under replies, from `koko_memory` tool calls),
  `activityPhrases.ts` status phrasing, `marks.tsx` state marks.
- `CreatePal.tsx` (~330): preset card grid up front (incl.
  Riri's bundled portrait), inline "Describe with AI" card,
  required explicit Model, identity + personality fields.
  `DeletePal.tsx`, `Field.tsx` shared form rows.

### Chat apps (channels)

- `channels/ChatApps.tsx` (~303): "Chat apps" section of Pal
  settings — talk to the Pal from Telegram, Discord, or Slack.
  Per-connection status in plain words, tokens taken once into
  the daemon secret store and never returned, who may talk,
  which chats it may answer in, group-reply behavior, guest
  access, short per-platform setup steps. All outbound; no
  webhook/server. Daemon side is large (discord/slack/telegram
  + supervisor + judge + secrets under
  `crates/koko-daemon/src/pals/channels/`), but that ships
  inside bundled kokod; the client port is the settings UI +
  `pals.channels.*` calls only.

### Transfer / packages

- `transfer/TransferDialogs.tsx`: Export (include memory /
  about-you, both off unless chosen), Import (inspect what a
  package holds and asks for before install; Install makes a
  new Pal with routines off; Update brings a newer version to
  its origin Pal and keeps user edits), Move to computer
  (network members; local copy removed only after the other
  computer took it). `transfer/logic.ts` + tests, `remote.ts`,
  `store.ts`.
- Protocol side: `pal_packages.rs` (package file/routine/skill
  info, gaps, origin, install/update results), `pals.move`,
  `peer.pals.adopt`, network capability `pals.transfer.v1`
  (`PALS_TRANSFER_V1` in `network.rs`). File-picker/save-dialog
  behaviour is part of the surface on Windows.

### Learning / memory

- `learning/LearningSettings.tsx`: nightly review switch (on
  while memory is on), weekly tidy switch (one for every Pal),
  last review, "Run review now". `learning/DescribePal.tsx`:
  describe-the-Pal draft (name/personality/emoji/starter
  skills; nothing saved until Create; no avatar generation).
- `SavedMemories.tsx` (~241): one scope's entries grouped
  About you / Preferences / Projects / References, search via
  `memory.search`, in-place edit saving as you type, optimistic
  concurrency via `updated_at` ("Use latest" / "Keep my
  changes"). Reused in Pal settings, Settings > Memory, and
  receipt-opened entries.
- New Settings page `settings/Memory.tsx` ("Whose memories" +
  "Saved memories" sections, scope picker About you first then
  each Pal, unsupported-daemon copy "Saved memories need a
  newer Koko on this machine.").
- Daemon: `pal_memory/` (FTS, shards, secrets, prompt, the
  `koko_memory` tool) and `orchestrator/pal_learning.rs` —
  again inside bundled kokod; client sees `memory.*` +
  `pals.learning.*` + receipts in the transcript.

### Onboarding

- New first-open Pals onboarding (`pals/Onboarding.tsx`, ~335):
  step 1 Meet your Pal (starter/preset pick, quick rename, or
  custom creation), step 2 Model + About you + Capabilities
  (Memory/Tasks/Automations/Skills, optional Chat apps setup).
  This is a second onboarding flow beside the existing one;
  when it triggers vs the workspace onboarding is a behaviour
  to record, not guess.
- Existing onboarding: polish only (fullscreen layout, card
  heights, workspace skip, scan overlap/copy fixes) plus the
  provider list change below. `onboarding/model.ts` diff is
  just `cursor` -> `grok-build` in `AGENT_ORDER` and the
  `grok login` command.

### Settings (non-Pals)

- New `memory` settings page (above) inserted before Agents.
- Settle lifecycle: `archive_settled_after` global setting
  (`never` default / 7 / 30 / 90 days; scheduled threads never
  auto-archive), per-project `older_after` override (absent =
  inherit), per-project `clean_on_settle` (remove git-ignored
  build output when a thread settles). Settings search gains
  `auto-settle`, `archive-settled`, `project-auto-settle`,
  `clean-on-settle` controls. Daemon does the sweeping; the
  client port is rows + copy + persistence round-trip.
- Rebindable shortcuts: `open-settings` (mod+,),
  `toggle-thread-panel` (mod+b), `toggle-dock` (mod+j),
  `undo-sidebar-action` (mod+z) become real keybindings with
  terminal-ownership rules (focused terminal off macOS keeps
  the shipped chord; explicit binding overrides). These were
  fixed chords before; the Keyboard settings page gains rows
  and the dispatch semantics change.

### Composer / transcript / sidebar (non-Pals)

- Interaction modes (#111): Plan / Debug pickable for a new
  chat (not for task runs or the Coordinator), persisted per
  thread, overridable per turn, recorded on `turn_started`,
  kept in history rendering. Composer gains the picker;
  transcript gains the mode marker. `InteractionMode` already
  existed in protocol; the new bits are the turn field and UI.
- Pal composer variant: chat-only mode (attach + text + send
  only), read-only with "Select a model above to wake <Pal>
  up…" until a model is chosen, "Message <Pal>…" placeholder,
  dual-send while a Pal turn runs.
- Composer edit menu (right-click, chip-aware source offsets)
  and "Copy prompt link" picker item (link prefills a draft,
  never sends; truncation/attachment caveats in feedback copy).
  Prompt/thread links also from menus; unknown-host refusal
  names the host. Mention picker stays open across spaces.
- Sidebar: unread pill now shrinks into its thread once shown
  (`sidebar/pillExit.ts` + Presence exit); archive-undo
  restores the snooze; snooze end posts a system reminder.
- Notes: dock shows section counts + each note's author
  (capped label), whole-message saves anchored to their
  message, code excerpts marked/bounded.
- Projects: pick several folders for a new project
  (`dialogs/NewProject.tsx` is new; Folders dialog changed);
  CLI imports folders from a workspace file (daemon/CLI side).
- Diff: switch comment side from the keyboard.
- Palette: spoken search-result count + empty line
  (`nav/paletteSpoken.ts`, accessibility).
- Side chats: archive with parent, default supervised, unused
  side chat discarded when its tab closes.
- Providers: Grok Build + Cursor become one native provider
  (`grok-build`, `packages/koko-client/src/unifiedProviders.ts`);
  provider status refresh + Claude Bash file-write previews in
  transcript; UltraCode offered on Claude 5.6 models (daemon).
- Mobile-only (out of desktop port scope, listed so nobody
  chases them): Pals screens, diff comments, note selection
  save, compare-run switching/labels, snooze toast, quote ->
  side chat, spoken status levels, package-security checks.

## Daemon / protocol / RPC changes (bundled-kokod client view)

Protocol diff is **purely additive** — verified against the
schema snapshots: method registry +45 / -0, scopes +90 lines /
-0, settings schema +30 / -0, events +4 / -0, transcript +13 /
-0. No method removed or renamed; no settings key removed.
Specifically on the rumoured rename: there is no `message_route`
rename in protocol — `message_route` exists only inside the
daemon's group-plan internals (`pals/plans.rs`,
`orchestrator/pal_group_plans.rs`), new code, not a wire name.
Existing koko-rune RPC calls keep working against a 6b5042c
kokod; what breaks is completeness, not compatibility.

New methods (45), all `orchestration:read` for reads and
`orchestration:operate` for writes:

- Pals core: `pals.list`, `pals.get`, `pals.create`,
  `pals.update`, `pals.set_flags`, `pals.lifecycle`,
  `pals.duplicate`, `pals.delete`, `pals.open`, `pals.versions`,
  `pals.avatar.get`, `pals.avatar.set`.
- Memory: `memory.scopes`, `memory.list`, `memory.read`,
  `memory.search`, `memory.update`, `memory.delete`,
  `memory.clear`.
- Groups: `pals.groups.list`, `.create`, `.update`, `.delete`,
  `.messages`, `.send`, `.continue`, `.stop`,
  `pals.groups.plan.act`, `pals.groups.plan.edit`.
- Drafts/learning: `pals.drafts.create`, `pals.learning.get`,
  `pals.learning.set`, `pals.learning.run`.
- Packages/transfer: `pals.packages.export`, `.inspect`,
  `.install`, `.update`, `pals.move`, `peer.pals.adopt`.
- Channels: `pals.channels.list`, `.create`, `.update`,
  `.delete`, `.test`, `.set_secrets`.

New protocol modules: `pals.rs` (profile/capabilities/avatar/
lifecycle/presets/versions, memory scopes+entries, group
types), `pal_channels.rs`, `pal_group_conversations.rs`
(attachments, plan/step types), `pal_learning.rs`,
`pal_packages.rs`. Change notifications exist as types
(`PalsChangedNotification`, `PalGroupsChangedNotification`,
`PalChannelsChangedNotification`, `MemoryChangedNotification`)
— how they are delivered (events topic vs poll) must be read
from `pals/store.ts` / client `pals.ts` before wiring; do not
assume the threads pattern.

Other wire-visible changes:

- Settings: `archive_settled_after`, project `older_after`,
  project `clean_on_settle` (above). Unknown-key tolerance
  matters both ways: old client + new kokod must not wipe the
  new keys on save.
- Transcript/events: `turn_started.interaction_mode` (absent =
  `default`, incl. pre-mode turns). `Event::is_known_kind`:
  stored logs skip unknown event kinds from a newer daemon
  instead of failing — the client-side transcript decoder
  should match that tolerance.
- Network: `pals.transfer.v1` capability; comparison group
  carried in peer list snapshots; group-sync no longer clones
  a second copy of a group repo (behaviour, daemon-side).
- Daemon fixes that change observable behaviour but need no
  client code (they arrive free with the kokod pin bump):
  settings flush-before-rename, move keeps pin, watchdog
  honors silent-turn for every agent, side-chat archive/
  supervised defaults, settle sweep + clean-on-settle,
  worktree removal finish/restore, hunk-staging symlink/gitlink
  refusal, malformed WS/HTTP frames answered without echoing
  content, spawn-env control-plane key stripping, provider
  servers stopped when daemon dies, GitLab pipeline links +
  SSH-remote HTTPS port, commit drafts from the staged set,
  tasks child-update reconciliation.
- Release gate now requires a daemon compatibility file
  (#1818) — check whether the bundled-kokod packaging/upgrade
  smoke needs to carry or check it.

## What in koko-rune becomes stale or wrong

- **Pin + refs + parity numbers**: `ci.yml` bundled-kokod ref
  and `tools/refs` capture scripts/workflows all name
  3a8730e; every quoted parity % is old-pin until recapture.
  `docs/port-map.md` / AGENTS.md still say v0.4.4/v0.4.6-era
  base in places.
- **Sidebar** (`src/main.rs` sidebar + seeded scenes): missing
  Pals grid + Groups area entirely; Pal threads would show as
  ordinary chats against a new kokod (wrong, not just missing);
  unread-pill exit animation differs.
- **Settings** (`src/settings.rs`): no Memory page; no
  archive-settled / per-project auto-settle / clean-on-settle
  rows; Keyboard page missing 4 rebindable rows and dispatch
  still treats mod+,/mod+b/mod+j/mod+z as fixed.
- **Composer/transcript** (`src/transcript.rs`, composer in
  `src/main.rs`): no Plan/Debug picker or history marker, no
  chat-only Pal variant, no edit menu / copy-prompt-link item,
  no memory receipts under replies.
- **Onboarding** (`src/onboarding*.rs`): no Pals first-open
  flow; provider order still lists `cursor` where v1 now has
  `grok-build` (accounts/agents surfaces likewise).
- **Daemon client** (`src/daemon.rs` + `*_rpc.rs`): none of
  the 45 new methods; no Pal/group/memory state; settings
  save must be audited for unknown-key preservation before
  the kokod pin moves, or the new settle keys get wiped.
- **Dock notes**: section counts / author labels missing.
- **Projects dialog**: multi-folder new-project flow missing.
- Not stale: terminal, dock structure, tasks, machines,
  search, editor — only the small diffs named above touch
  them. Mobile additions are out of scope for the Windows
  desktop deliverable.

## Ordered port slices (rough size)

Sizes are lane-sized guesses (S = one small lane, M = one full
lane, L = multi-lane), desktop only. Order is dependency +
visible-surface first; each slice records v1 behaviour first
(rust-anything) and gates on recaptured refs where visual.

1. **Pin bump** (S): bundled kokod + `tools/refs` V1_REV ->
   6b5042c, settings unknown-key preservation audit, upgrade
   smoke (old kokod -> new) in CI, port-map pin line. Land
   first so every later slice builds on the real daemon.
   (Reconcile with existing `feat/pin-6b5042c`.)
2. **Refs recapture** (M): all existing scenes at 6b5042c +
   new Pals scenes (below); publish the new honest baseline
   mean, labelled with the pin.
3. **Pals read path + sidebar grid** (L): `pals.list/get`,
   change feed, Pal-thread filtering, 4-col grid, menus,
   pin/hide, reorder, empty/hidden states, Groups area rows
   (read-only). This is the surface every screenshot shows.
4. **Pal 1:1 chat** (M): `pals.open`, hero/chip, chat-only
   composer + no-model gate, Desk strip, receipts. Reuses
   transcript; mostly dressing + composer variant.
5. **Create/edit/delete Pal + onboarding** (M): preset grid,
   Describe-with-AI draft (`pals.drafts.create`), explicit
   model, avatar picker, delete confirm, first-open Pals
   onboarding trigger rules.
6. **Pal settings drawer + detail pane** (L): two-pane drawer
   (9 sections), Work/Safety/Mind/Device tabs. Split by tab
   if needed; Device tab is mostly status copy.
7. **Memory** (M): `memory.*`, SavedMemories component,
   Settings > Memory page, receipt-opened entry, conflict
   choice. Feeds slices 4/6; can start after slice 1.
8. **Group conversations** (L): create group, GroupChat page,
   @mention composer, Split work / plan card
   (`pals.groups.plan.*`), conversation settings, stop/
   continue. Depends on 3 + 4 patterns.
9. **Chat apps** (M): channels list/create/update/delete/
   test/set_secrets UI in Pal settings; secret-entry handling
   (write-only, never echoed back).
10. **Transfer/packages** (M): export/import inspect/install/
    update dialogs, move-to-computer, remote Pals in sidebar
    (computer filter), `peer.pals.adopt` receiving side.
11. **Learning** (S): learning rows in Pal settings,
    `pals.learning.*`, last-review/run-now states.
12. **Non-Pals tail, batched by surface** (S each):
    settle/archive settings rows; 4 rebindable shortcuts +
    dispatch rules; Plan/Debug picker + transcript marker;
    composer edit menu + prompt/thread links; notes counts/
    authors; multi-folder new project; grok-build provider
    rename in onboarding/accounts; unread-pill exit;
    snooze-end reminder; palette spoken count; diff comment
    side key. Several are daemon-free wins and can interleave
    with the L slices to keep parity moving.

## Refs recapture must cover

- Every existing scene (sidebar, transcript, composer, dock,
  settings, onboarding, palette, machines, tasks, terminal)
  light + dark at 6b5042c — sidebar/settings/composer scenes
  change shape even with zero Pals.
- New Pals scenes, mirroring v1's own fixture states
  (`apps/gpuix/src/pals/pals.shots.ts`): `empty`, `sidebar`,
  `both` (grid + drawer), `floating`, `floating-working`,
  `pal-chat`, `group-chat`, `pal-detail`, `pal-detail-tabs`
  (each tab), `create`, drawer pages `memory`, `model`,
  `chat-apps`, `lifecycle`. Seeded data must include pinned/
  hidden/remote Pals and a group with a plan, or the grid
  scenes measure an empty product.
- Settings > Memory (populated + unsupported), settle rows,
  Keyboard page with the 4 new rows.
- Composer: Plan/Debug picker open, chat-only Pal composer,
  no-model gate, edit menu, copy-prompt-link feedback.
- Onboarding: Pals first-open steps 1-2, plus existing flow
  with grok-build in the provider list.
- Capture harness note: v1 now ships `pals.fixture.tsx` +
  `pals.shots.ts` — drive those states from `tools/refs`
  instead of inventing seed data, same as existing scenes.

## Risks

- **Scale**: Pals is a second product (~8k lines of new
  desktop UI in the files sampled alone; PalDetailPane +
  GroupChat + PalSettings ≈ 3.1k). Treating it as one slice
  will stall the heartbeat; the slice order above is the
  mitigation. Parity mean will fall on recapture and stay
  depressed until slices 3-6 land — report it labelled, do
  not defend the old number.
- **Licence/attribution**: Pals UI is adapted from Apache-2.0
  upstream work (XD Inc.), noticed in `third_party/
  pals-upstream/` and per-file headers. Ported UI must keep
  the attribution story straight in koko-rune (headers/notices)
  — decide once, in slice 3, not per file.
- **Avatar assets**: preset portraits (incl. `riri.webp`) are
  binary assets in v1; bundling them into the single exe is a
  packaging decision (size, licence) — the daemon also embeds
  `riri.webp`, so check what `pals.avatar.get` returns before
  shipping copies.
- **Secrets**: chat-app tokens and memory secrets are
  write-only into the daemon store. The client must never log,
  persist, or re-display them; seeded scenes must use fake
  tokens. Same care for package export (memory/about-you
  opt-in defaults off — keep them off).
- **Multi-computer**: remote Pals, move, and adopt ride the
  network/peer surface; a wrong capability check
  (`pals.transfer.v1`) can strand a Pal mid-move. Port the
  failure copy, not just the happy path.
- **Settings wipe**: unknown-key preservation on settings
  save is the one place the pin bump alone can destroy user
  data (new settle keys). Audit before slice 1 lands.
- **Onboarding trigger**: two first-open flows now exist;
  guessing when Pals onboarding fires will produce a wrong
  first-run for Grope's device test. Record from v1 source
  (`pals/store.ts`, `App.tsx`) before slice 5.
- **No device verdict yet**: scroll retest from the 3a8730e
  build is still pending; do not let the pin move reset that
  debt — the first 6b5042c zip sent must name its pin and
  bundled kokod, unsigned, as always.

## Appendix: pin-lane summary (feat/pin-6b5042c, reconciled r36)

# v1 delta `3a8730e` -> `6b5042c` (v0.5.0)

Audited 2026-12-26 via GitHub compare API + per-file
protocol reads:
`3a8730e9bbb70a4644c31d86534159748ba04df5` (v0.4.6) ->
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (koko main,
merge PR #1871, 0.5.0 release bump; re-verified main at
lane start 2026-12-26). 305 commits, 492 files
(+50565/-2099), no files removed. The bulk is Koko Pals
(#1859, stacked group/chat-app/transfer/learning lanes)
plus ~90 small desktop/daemon/mobile PRs (#1782-#1871).
Bundled kokod pin and refs capture target move to
6b5042c together in this lane (`src/bundle.rs`
`KOKOD_PIN`, `.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`, five `refs-*.yml` +
`tools/refs/` harness, trigger branch
`feat/pin-6b5042c`, cache `refs-addon-6b5042c-v1`,
`reference-6b5042c/` dirs). Seed version strings move
0.4.6 -> 0.5.0 (`xtask/src/seed.rs`). Parity vs
`3a8730e` refs is now stale-pin; no number in this lane
is vs 6b5042c until capture lands and is re-measured
(`docs/refs-6b5042c.md`).

## Daemon protocol compat: no breaks found

Checked `crates/koko-protocol/src/*.rs` at both revs
(text diff via contents API):

- `PROTOCOL_VERSION` stays 1 both sides; the client's
  `daemon.info` gate (`src/daemon.rs`, `src/bundle.rs`)
  needs no change. `crates/koko/src/bin/kokod.rs` and
  the `--desktop-startup-id` bootstrap still exist.
- `methods.rs`, `model.rs`, `event.rs`: purely
  additive (0 removed lines). New params/fields are
  `#[serde(default, skip_serializing_if)]` (e.g. git
  commit-message `include_unstaged`, GitLab
  `external_url`, turn `interaction_mode`, settle
  `archive_settled_after`/`older_after`/
  `clean_on_settle`), so existing client payloads stay
  valid and new result fields are ignorable.
- Remaining protocol files unchanged except: `rpc.rs`
  parse-error string no longer echoes the supplied
  jsonrpc version, `fork.rs` doc comment (side chats
  now default `supervised` daemon-side), `process.rs`
  spawn-env strip hardening, `move_thread.rs`/
  `network.rs` small additions. No method renamed or
  removed, no new required field on any RPC the client
  calls. No client fix needed in this lane.

## Owed: Pals RPCs (daemon half rides the pin)

44 new methods, none called by the client yet, UI not
ported in this lane: `pals.list/get/create/update/
set_flags/lifecycle/duplicate/delete/open/versions`,
`pals.avatar.get/set`, `pals.groups.*` (list/create/
update/delete/messages/send/continue/stop/plan.act/
plan.edit), `pals.drafts.create`, `pals.learning.
get/set/run`, `pals.packages.export/inspect/install/
update`, `pals.move`, `pals.channels.list/create/
update/delete/test/set_secrets`, `memory.scopes/list/
read/search/update/delete/clear`, `peer.pals.adopt`.
Desktop Pals surface (sidebar grid, Pal chat/detail,
groups, onboarding, settings Memory row) is a whole
new surface owed as its own lanes; refs capture at
6b5042c will show it in sidebar scenes.

## Desktop-visible, owed (not ported in this lane)

- Interaction modes: Plan/Debug pick for a new chat
  (#1800), one sent turn (#1838), history kept (#1852).
- Bindable keys join: sidebar undo (#1798), dock
  toggle (#1812), thread panel toggle (#1835),
  Settings shortcut (#1846); composer edit menu
  (#1802); prompt/thread link copy (#1795).
- Notes: author in list/dock (#1821/#1840), section
  counts (#1840), bounded code excerpts (#1807),
  whole-message save anchor (#1791).
- Side chats archive with parent (#1799), default
  supervised (#1834), discard unused on close (#1848).
- Settle: archive after chosen time (#1830), clean
  build output (#1806), per-project auto-settle
  (#1845). Snooze restore on archive undo (#1832),
  OS reminder on snooze end (#1842).
- Grok Build provider, shown as one with Cursor
  (#1863). New project: pick several folders (#1822).
  Palette speaks search result count (#1844). Diff
  comment side switch from keyboard (#1797). Pulls:
  followed polling stops after GitHub refusal (#1804),
  GitLab job external link (#1829). Onboarding
  fullscreen polish (#1789), scan overlap fix.

## Daemon-only / mobile-only

Daemon fixes ride the kokod pin (settings flush,
unknown event-kind skip, group-sync, watchdog silent
turn, spawn-env strip, ws/http error echo, worktree
removal atomicity, provider server lifetime, task
child reconcile). Mobile-only changes (Pals screens,
compare siblings, quote part, snooze toast, security
package checks) have no desktop surface: skip.
