# v1 delta audit: 49fe014 (0.4.3) -> d80a6a2 (0.4.3)

Audit 2026-12-24. Pin target
`d80a6a22e8060f4bd1df13ad270eecd82406d10b` (2026-12-24T05:52:14Z,
merge PR #1705 daemon git-log signature; verified still koko
main at audit start). Compare `49fe014...d80a6a2` via GitHub
API: 72 commits (43 non-merge), 229 files — 157 `apps/gpuix`,
19 `crates/koko-daemon`, 17 `packages/koko-client`, 13
`apps/mobile`, 12 `crates/koko-protocol`, 4 `crates/koko-store`,
3 `crates/koko-git`, cli/drivers/DESIGN/GUIDE rest. Version
stays 0.4.3 (no release bump, no releaseHistory change), FORK
commit unchanged `a84c94ae` (verified both revs).

Wire change is additive only: new method
`projects.members.dismiss` (clone-failure dismiss) +
`PendingMember.dismissed` (defaulted), `root_id`/`thread_id`
params on `git.branches`/`git.switch_branch`/`git.stash_*`
(defaulted, feature `projects.roots.git_actions.v1`),
`Usage.cache_write_1h_tokens` + `ModelPrice.
cache_write_1h_per_million` (both defaulted). Store migration
adds `turn_usage.cache_write_1h_tokens` (default 0). Old
payloads decode unchanged; seed shapes stay valid, seed
version strings stay 0.4.3. Bundled kokod moves pin with the
refs (`docs/refs-d80a6a2.md`), so daemon/store/client halves
arrive via the pin; desktop rendering is owed below.

Status key as before: **owed** = desktop-visible and
missing/partial in koko-rune, **snap-possible** = may move a
seeded frame (re-measure decides, never assumed), **n/a** =
no corresponding surface/mechanism today or substrate-only.

## Desktop (`apps/gpuix`, 157 files)

Most of the file count is one sweep: **ed1a20a loading marks
shared with the phone + what the agent is doing** (kit
`Working`/`Spinner`/`Skeleton`/`PixelMark`, transcript
`ConversationLoading`/`liveMark`, and a loading-glyph swap
across dock/settings/nav/requests/tasks/onboarding/etc.).
Seeded frames are settled scenes, so likely snap-neutral
except any frame that paints a running/loading mark at rest
(tasks running glyph, transcript working header) —
snap-possible, capture decides. Porting the whole mark
system is owed as its own slice, not this lane.

- **1e6f5b0+ecb3712+c03e5d7+5384549 file editor: replace,
  match options, go to line — owed, snap-possible (dock
  editor).** `dock/FileEditor.tsx` + `fileFind.ts`: replace
  row (chevron/`refresh-cw` toggle), case/word/regex match
  options, go-to-line, quiet narrow find bar. Seeded editor
  frame shows the find bar state it was seeded in; capture
  decides whether the resting chrome moved.
- **6fd4cf6+e3b2d7e image preview: mark up an image, copy
  the marked region — owed.** `motion/ImageMarkup.tsx`,
  Mark up button in the preview bar. Interaction surface;
  seeded previews frame snap-neutral unless the button
  paints at rest (snap-possible, dock previews).
- **026d6cb project folders: switch branches and stash in a
  project folder — owed.** Desktop half of the `root_id`
  git actions above (`dialogs/Folders.tsx`, environment
  panel); daemon half arrives via pin. Hide for folders
  without `projects.roots.git_actions.v1`.
- **a2abbfb clone failure dismiss — owed.** Desktop affordance
  for `projects.members.dismiss`; dismissed pending members
  show no problem and are not retried until asked
  (`projects.members.retry` revives). Daemon half via pin.
- **499e077 schedules: new schedule takes its keeper's zone
  — owed.** `schedules/homes.ts` `draftZone`: new draft
  inherits the keeper machine's zone once known; existing
  schedules keep their saved zone when Runs on changes.
  Editor-only; seeded schedules snap-neutral.
- **476614b+19b2c1a+be49173+229dc4a composer queued rows —
  owed, snap-possible (composer).** Mention labels on queued
  follow-up rows, pause state/labels readable in narrow
  rows, update row detail uses the wide row, update titles
  held in narrow rows. Seeded composer may paint a queued
  row; capture decides.
- **4402149 pulls: unrestorable review draft stays read-only
  — owed.** `pulls/useReview.ts` guard; interaction-only.
- **92c77a4 search: title reason for partial archive hits —
  owed.** `nav/archiveSearch.ts` `matchReason` now uses the
  shared search-text matching (phrase or every word, folded)
  and only calls a snippet the reason when it holds a query
  term; widest-tier title-word hits read as title matches.
  Pairs with store word search below.
- **d2d9f27+155404f pricing: edit the one-hour cache-write
  price; model name readable in saved prices — owed,
  snap-possible (settings/usage).** New price field above;
  koko-rune must at minimum decode/preserve
  `cache_write_1h_per_million` so a save does not drop it.
- **82c657a usage: cache writes count as input, connect
  missing points — owed, snap-possible (usage surfaces).**
  `usage/activity.ts`: tokens = input + cache_write +
  output (was input + output); chart connects across
  missing points.
- **64ffd0b+f88103b+62271a4 glyphs — owed, snap-possible.**
  Show commit history `git-commit` -> `git-graph`; mermaid
  zoom actions get their own glyphs; Create schedule gets
  the add glyph.
- **e69149f+2f9470a perf(home) — n/a as paint.** Real
  composer while messages load; smoother Settings return on
  large threads. Behaviour/perf, no seeded-frame chrome.
- **32c8e95 Linux settings monitor ends with the app — n/a**
  (v1 substrate; koko-rune has no such monitor).

## Daemon / protocol / store / client (arrives via bundled pin)

- **cccfec2 git log signature checks kept out of parsed log
  reads** (PR #1705, the pin head itself), **4499d5f protobuf
  C output classified generated** (`koko-git/generated.rs`),
  **92735ac/202e5b8 worktree forget/retry races**,
  **ea32d9c steered timer run permission**, **9c83b9e unknown
  settings kept, unknown providers set aside** (forward
  compat), **e4ddc9d store search: separate words, exact
  phrase first** (`thread_history.rs`, pairs with archive
  title-reason above), **a809ffc one-hour Pi cache-write
  pricing** + store migration, **166adbb/d91e391 client
  machine eligibility/revocation routing**. No other new RPC
  method, event kind, or breaking schema change.

## Mobile (`apps/mobile`, 13 files) — not ported

RTL Arabic/Hebrew composer drafts (7dce952), find selection
stability (e2368e8/c9cd0cc), schedules proposal-revision
guard (38253cb), reconnect list-read coalescing (9c8541a),
loading-mark shares. Mobile-only; named here, not ported
(desktop-first, mobile later per roadmap). Note RTL prose
direction also touches shared client text-direction helpers;
desktop prose RTL is not in this delta's desktop commits.

## Owed after this chase

Desktop delta port: loading-mark system, file-editor
replace/match/go-to-line, image markup, project-folder git
actions, clone dismiss, keeper zone, queued-row labels,
review-draft guard, archive title reason, 1h pricing field,
usage token counting, glyph swaps. Small items ported in
this lane are recorded in their commits; the rest stay owed
for sibling lanes. Refs re-capture at d80a6a2 + parity
re-measure: see `docs/refs-d80a6a2.md`. Until that lands,
every parity number stays labelled vs `reference-49fe014/`,
never as vs latest main. Delete `reference-49fe014/` dirs
in a separate commit once the new gate is accepted.

Superseded as pin target mid-lane by `4f45f35`
(`docs/v1-4f45f35-delta.md`); this audit stands for the
49fe014..d80a6a2 bulk. Small ports landed in this lane:
usage token counting, 1h pricing field, queued mention
labels, Create-schedule add glyph. Keeper zone, clone
dismiss, archive title reason, glyph swaps for commit
history/mermaid have no corresponding rune surface yet
(no Runs-on keeper picker, no pending-member clone UI,
no archive match-reason label, no mermaid zoom/history
action) and stay owed with those surfaces.
