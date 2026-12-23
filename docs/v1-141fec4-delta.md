# v1 delta audit: 62b5248 (0.4.2) -> 141fec4 (0.4.2)

Audit 2026-12-23. Pin target
`141fec47af1b226aa64c808a1e138780c3ef9de5` (2026-12-23T16:52:16Z,
merge PR #1670). Compare `62b5248...141fec4` via GitHub API:
60 commits (incl. 22 merges), 134 files — 49 `apps/gpuix`,
34 `apps/mobile`, 23 `assets/readme`, 12 `crates/koko-daemon`,
7 `crates/koko-drivers`, 4 `packages/koko-client`, root docs
rest. Version stays 0.4.2 (workspace `Cargo.toml` unchanged in
version). **Zero files under `crates/koko-protocol`,
`crates/koko-store`, `crates/koko-git`, `crates/koko-client`
(Rust), or `crates/koko`** — no wire schema, RPC method, event,
or store-schema change; daemon/driver changes ride existing
notice/transcript shapes. Seed shapes therefore unchanged; only
the pin strings move. Bundled kokod moves pin with the refs
(`docs/refs-141fec4.md`).

Status key as before: **owed** = desktop-visible and
missing/partial in koko-rune, **snap-possible** = may move a
seeded frame (re-measure decides, never assumed), **n/a** = no
corresponding surface/mechanism today or substrate-only.

## Desktop (`apps/gpuix`, 49 files)

- **593bf23+2986c5c usage rings split 5h/weekly — owed,
  snap-possible (sidebar rail).** `nav/NavRail.tsx`:
  `railWindows()` groups limits by `windowLabel` ('5h' /
  'Weekly'), ring becomes two half-arcs (top 5h, bottom
  weekly, `ringArc` in `motion/success.ts`, 5h arc shortened
  above the provider logo). koko-rune rail usage
  (`docs/usage-limits.md`, recorded at 62b5248) paints one
  binding-limit ring; split-half geometry + labels owed.
  Seeded sidebar frame may or may not carry limit data —
  capture decides.
- **24be23d sessions: name the agent when resume titles
  collide — owed.** `nav/Sessions.tsx` +
  `nav/sessionPickerModel.ts`: colliding resume titles gain
  the agent name. Snap-neutral unless seeded titles collide.
- **a267c76+5b5d139 files: copy a file itself from file
  menus — owed.** `platform/os.ts` copy-file, wired in
  `dock/Explorer.tsx`, `transcript/threadFiles.ts`,
  `transcript/EditedFiles.tsx` menus. Menu item only;
  seeded frames (menus closed) snap-neutral.
- **2919c24+2454237 requests: declined question answers
  return to composer — owed, snap-possible (requests/
  composer).** `requests/Question.tsx`, `ExpiredNotice.tsx`,
  `composer/store.ts`, `packages/koko-client`
  `questionDrafts.ts`: decline/expire restores typed lines
  *and attachments* (`draftRestoreAttachments`,
  `restorePending`, title "Your typed answer is saved" when
  pending-only, hint wraps at narrow widths). koko-rune
  expired-notice path predates attachments/pending arm.
- **f6b138f changes: filter changed files by path — owed,
  snap-possible (dock changes/pulls).** `dock/Diff.tsx`
  path-filter field reusing `pulls/changes/model.ts`
  `filterFiles`. New chrome row in the changes pane; seeded
  dock-changes frame likely moves.
- **8f381e6+434ec23 composer: queued Steer showing at rest
  — owed, snap-possible (composer/requests tray).**
  `requests/ComposerTray.tsx`: Steer stays visible on every
  queued row at rest, other actions reveal on hover/focus,
  remove keeps its slot. Seeded tray rows (if any queued)
  move; otherwise interaction-only.
- **43caa04+ae5ecc4 settings: search filters Tools page
  servers — owed, snap-possible (settings).**
  `settings/Tools.tsx` + `toolsModel.ts`: page search now
  filters MCP servers, duplicate Clear search dropped.
  Seeded settings frames don't open Tools — likely
  snap-neutral, owed with Tools depth.
- **3d3c704 markdown outline one tab stop, arrow keys —
  owed.** `dock/MarkdownPreview.tsx` + `markdownOutline.ts`:
  roving tabindex/arrow navigation in the outline.
  Interaction/a11y only, snap-neutral.
- **901d38d native: nested columns layout freeze + FORK pin
  move — n/a as UI, load-bearing for refs.** `native/FORK`
  commit `40483e47` -> `a84c94aeb43beae5a035f792c4bc20e3ba1038c9`
  (zed `cce15e40` -> `56e89201`): vendored taffy 0.13.0, two
  measurement-cache entries per slot, deeply nested flex
  columns stop re-measuring/freezing. No intended pixel
  change, but it is the renderer refs must capture with:
  stamp guard + cache key `refs-addon-141fec4-v1` force a
  fresh addon build; logs must show
  `building fork addon for FORK commit a84c94ae…`.
- Small: `composer/ModelPicker.tsx` 1-line, motion glyph
  tweaks (`actionGlyphs.ts`, `iconMotion.ts`, `success.ts`
  ringArc), `transcript/markdown.tsx`/`ThreadVideo.tsx`/
  `Requests.tsx` 1-3 line touches — absorbed in re-measure.

## Daemon (`crates/koko-daemon`, 12 files) — bundled kokod gains, no port owed beyond client behaviour

- **a91aa5c+85f7bfd kept reply pictures:** new
  `kept_images.rs` (340 lines) — daemon keeps a copy of each
  picture a reply names, evicts oldest-first even on shared
  timestamps; `http.rs` +9 serves them. No protocol change
  (existing asset/http surface). Client-visible only as
  pictures surviving; transcript image rows unchanged shape.
- **6c81394 Windows terminal tree kill:** `terminal.rs`
  +481 — closing a Windows terminal ends what it started
  (job-object/tree teardown). Bundled kokod on Windows
  gains it by pin move; koko-rune terminal UI unchanged.
- **92ad61d metered-link self-update hold:** new
  `metered.rs` (136 lines), `self_update.rs` holds
  background downloads on metered links. Desktop-managed
  bundled kokod never self-replaces anyway; n/a to shell.

## Drivers (`crates/koko-drivers`, 7 files) — notice text only

- **5ad38ab omp:** empty model list says why.
- **ac5bffb+e05f04e pi:** retry notice carries attempt/max/
  wait (`retrying in 5 s (attempt 2 of 5, …)` shape via
  `retry_notice`), empty reason named.
- **e63c489+dc5a5f4 opencode:** retry timing + compaction
  reason, stale detail cleared.
  All ride the existing `DriverEvent::Notice` + retry-notice
  data; koko-rune live notice rendering already consumes
  that shape — wording arrives from bundled kokod, no
  client change. Snap-neutral (seeded scenes settled).

## Mobile (`apps/mobile`, 34 files) — n/a desktop, recorded

RTL prose for mostly Arabic/Hebrew replies (0ad0a33, PR
#1531), picker account/sign-in state from the chat's machine
(af4e00a), lightbox double-tap zoom to tap point, composer
paste-files-from-other-apps (new native modules), saved
sessions cleared on scope change, fuzzy skill matching,
question note/pick pairing + keyboard retention. Mobile
later; no desktop surface moves.

## Docs/assets — n/a

dfd123f 0.4.2 docs refresh (README/GUIDE/NETWORK/RELEASING,
readme webp set, packaging README trim). No code.

## RPC/protocol summary

No `koko-protocol` file touched: no new/changed RPC method,
event kind, or schema snapshot; `protocol_version` stays 1.
`packages/koko-client` changes are client-local
(`questionDrafts.ts` restore attachments, retry-notice +
text-direction tests). Fakedaemon seed shapes stay valid
as-is; re-capture is a renderer+desktop-chrome chase, not a
seed rewrite.

## Seeded-surface risk, ranked

1. dock changes (path filter row) — likely moves.
2. sidebar rail (split usage rings) — if seed carries
   limits.
3. composer/requests tray (Steer at rest, restore notice
   copy) — if seed carries queued/expired rows.
4. Everything else interaction/menu/mobile/daemon —
   snap-neutral by construction, verified by old-vs-new
   ref diff, not assumed.

## Addendum: main moved past 141fec4 during this lane

At lane start koko main was already
`e64be9ab21ac23146dde32e53ac59a333eab63c3` (2026-12-23T16:52:45Z,
merge PR #1648, 3 commits past 141fec4): daemon marks tools
whose agent exits before returning as result-unknown
(`koko-protocol` event/model + schema snapshots DO change
there), desktop keeps those rows muted not failed-red.
This lane completes the named 141fec4 pin exactly and labels
every number vs 141fec4; e64be9a is the next chase, not
folded in silently. Parity vs 141fec4 must not be presented
as vs latest main once e64be9a stands.

Further move during capture: main reached `49fe014`
(2026-12-23T17:09:43Z, 0.4.3 release bump, 18 commits past
e64be9a: changes multi-select, terminal exit marks,
schedules hidden-runs note, result-unknown narrow row,
find-count-visible-files, mobile PR-card long-press).
Next chase target is whatever main stands at then, audited
from 141fec4; this lane's numbers stay labelled vs 141fec4.
