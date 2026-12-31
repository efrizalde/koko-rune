# Pin chase: koko `4dcaca7` (v0.5.8) — 2026-12-31

Pin moved in this lane (r67-pin): `src/bundle.rs`
`KOKOD_PIN`, CI bundled-kokod checkout ref, the six refs
workflows (header, cache key `refs-addon-4dcaca7-v1`,
artifact `*-refs-4dcaca7`), `tools/refs/capture-v1-*.sh`
`V1_REV`, `capture-*.ts` output dirs
(`reference-4dcaca7`), `tools/refs/README.md`,
`docs/bundled-kokod.md`, `.gitignore` whitelist (added;
`reference-44e1640` whitelist and frames stay, labelled
old-pin evidence until new refs land), `APP_VERSION`
0.5.7 -> 0.5.8 and `assets/release-history.json` copied
verbatim from v1 `apps/gpuix/src/platform/
releaseHistory.json` at the new pin (+220 lines, the
0.5.8 entry dated 2026-12-31 with 53 links; diff vs the
0.5.7 copy is that entry only). Bundled-kokod identity
unchanged: own `KokoRune` root/data/bin, OS-chosen port,
own token, v1 `~/.koko` never read.

Audited range: `efrizalde/koko`
`44e16407c58ee05702896b6c861ace88cb463a0e` (v0.5.7) ..
`4dcaca7d27cb1a14bde82e59d8db4e7be95eefda` (merge PR
#2510, release bump 0.5.8), via `gh api compare`:
313 commits ahead, 175 files, +9130/-1634. This extends
`docs/refs-9c40a31.md`, which audited the first
44 commits (44e1640..9c40a31, PRs #2449-#2478) and
explicitly did not move the pin; its desktop/daemon/
protocol findings stand and are folded into the lane map
below rather than repeated. Everything past `9c40a31`
(PRs #2479-#2510) is new here. Note the 9c40a31 audit
warned the chase must target `bcc45be` or newer;
`4dcaca7` is well past it.

## Delta size by area

| Area | Files | +/- |
| --- | ---: | ---: |
| `apps/gpuix` (desktop) | 97 | +3638/-546 |
| `crates/koko-daemon` | 34 | +2669/-268 |
| `crates/koko-drivers` | 13 | +1859/-679 |
| `packages/koko-client` | 10 | +258/-49 |
| `crates/koko-store` | 5 | +271/-20 |
| `crates/koko-protocol` | 6 | +177/-8 |
| `apps/mobile` | 6 | +170/-40 |
| `crates/koko-git` | 1 | +21/-15 |
| root (`Cargo.toml` 0.5.8, lock, CHANGELOG) | 3 | +67/-9 |

Biggest desktop files: `settings/Projects.tsx`
+1213/-74 (revamp, #2479), `platform/releaseHistory.json`
+220 (this lane), `settings/projects.fixture.tsx` +224,
`composer/queuedEditHold.ts` +173 (#2477),
`Composer.tsx` +126/-26, `composer/
AttachmentTextPreview.tsx` +122/-28 (#2480),
`transcript/OutputView.tsx` +119 (new, #2480),
`pulls/detail/Reports.tsx` +132 (new, #2463),
`settings/projectsModel.ts` +124. The long tail of
`transcript/*` and `requests/*` +2..+6/-2..-6 files is
the #2480 chat-cards pass touching nearly every card.

## Desktop-visible changes, by r67 lane

- **pin** (this lane): version 0.5.8, release history,
  bundled kokod + refs harness at `4dcaca7`, above.
- **projects** (#2479): Projects settings revamp —
  per-project accordions, global defaults (worktrees,
  settling/archiving, source control + memory), extra
  folders/roots, `projectPages.ts` sub-pages,
  `projectsModel.ts`, fixture; Settings tab copy and
  search sections/controls rewritten (`sections.ts`,
  `SettingsScreen.tsx`, `skeletons.tsx`). Largest single
  surface in the delta.
- **settings**: the sections/search/skeleton plumbing
  above, plus About now reading 0.5.8 (pin lane).
- **chatcards** (#2480): chat cards revamp — card well
  fill/rim tokens (`codeSurface`/`borderLight`, glass
  frost rim), shell padding 14/12 -> 12/10, code radius
  10.4 -> 12 + `codeBar`, user bubble padding 6 -> 9,
  radius 12.8 -> 12, visible rim, action gap 8 -> 3,
  copy action via clipboard write with problem toast +
  label variant, `OutputView` dialog (own Find via
  `find/keys.ts` `registerOutputFind`), pasted-text
  attachments editable (`AttachmentTextPreview`,
  `PasteNotice`), request cards gain "Hide while I read"
  (`ApprovalHide`, collapsed bar slimmer), Pal turn cards
  and receipts trimmed. Nearly every transcript/request
  card file moves a few lines.
- **composer** (#2477, #2480, #2450): queued follow-up
  held while edited (`queuedEditHold.ts`, store +
  Composer wiring), editable pasted-text preview,
  attachment strip/label tweaks, plugin skill label
  plain "Plugin" (from the 9c40a31 audit; Rune
  `src/skill_text.rs` still has the old combined label).
- **transcript** (#2478, #2469, #2480): retry row clears
  once the retry lands (9c40a31 audit), limit-reset time
  named in thread, OutputView + copy-output, bubble/card
  metrics above, markdown/WorkRun/ToolPreviewBody trims.
- **pulls** (#2463, #2471, #2497): PR detail Reports —
  published report artifacts beside the description
  (`Reports.tsx`, `reportsModel.ts`, new
  `github.actions.artifacts`); guided-review reading
  order stored per PR (`github.pr.guide.get/set`,
  daemon `review_guide.rs`); deleted/denied repo miss
  remembered on Issues/Actions pages (negcache lane).
- **preview** (#2464, #2489): ZIP/JAR/WAR/EAR entry
  listing in the file pane without unpacking
  (`previewFiles.ts` `isZipContainer`, middle-truncate
  names, `files.read` `archive` field, daemon
  `files.rs` +301); other archives keep the plain note
  with new "could not list" copy for ZIP containers;
  permanently missing PDF remembered (negcache).
- **negcache** (#2462, #2475, #2492, #2497-#2500,
  #2504, #2508): shared negative cache grows from
  deleted folders to denied/not-found Git status, folder
  search refresh, branch reads, repository, pull request
  and PDF/media misses — bounded non-renewing window,
  account isolation, explicit refresh/retry bypass,
  late-reply guards (`negativeCache.ts` +72/-26, wired
  in Explorer, Issues, Actions, PdfPreview). No Rune
  equivalent found by grep in the 9c40a31 audit; verify
  before assuming.
- **delegation** (#2459, #2476, #2481, #2483, #2486,
  #2496, #2501, #2506): launches pause on full usage
  windows scoped to the models/account the delegate will
  run on, quota-retry wording, limit exits/start
  failures, no-reset-time windows; staggered relaunch
  after a pause lifts; waiting delegate named in status
  and wait views; stays running while queued/delegated
  work will restart the agent. Mostly daemon
  (`delegation.rs` +284/-76 + tests); Rune owes the
  waiting/paused presentation where it renders delegate
  state.
- **attach** (#2451, #2454, #2456, #2458, #2465, #2470,
  #2472, #2484, #2490, #2491): image format honesty —
  AVIF/HEIC `ispe` size + compatible brands, APNG/JPE/
  sequence/legacy names claim formats, animated PNG
  every frame, blank/pointer stubs keep specific errors,
  control/direction marks stripped from error names,
  oversized stills resized at attach and say "too large"
  not corrupt. Daemon `image_validation.rs` +424/-43,
  `thumbnail.rs` +227; surfaces through existing Rune
  attachment rendering/error text.
- **requests** (#2461, #2480, #2487, #2499, #2502,
  #2503): Auto read-only inspection runs cardless
  (drivers `permission.rs` +1495/-4, fail-closed on
  secret/mutating forms — cards simply stop appearing);
  hide-while-reading control; a label spelling another
  option id picks its own option (plan-approval
  disambiguation in protocol model); rewound turns drop
  late page/approval/question requests (also subagent
  prose #2473, root images #2493, published visuals
  #2495 — daemon/store, visible as absence).

Daemon-only (arrives with bundled kokod, no Rune UI):
the 9c40a31 list (long ACP answers whole, spawn/memory
warm bounds, checkpoint budget, damaged subagent record
isolated) plus credential handling left to Claude Code
(#2482, drivers login refresh/config trims), branch-read
bounds (#2485, #2466), after-snapshot kept on resend
(#2488), store projection/schema/group changes, git
crate tweaks. Mobile-only: `PrLinkCard`, `Files`,
`BranchNotice` and version/lockfile bumps — no Rune
mobile surface owed.

## Protocol changes

Additive only; no field removed or retyped, so the
bundled daemon stays wire-compatible with the current
Rune client while lanes port the new surfaces:

- `github.pr.guide.get` (orchestration:read) /
  `github.pr.guide.set` (orchestration:operate):
  `PrGuideStep`, `PrReviewGuide`, get/set params,
  `PrGuideResult { guide, stale }`.
- `github.actions.artifacts` (orchestration:read):
  list a commit's report artifacts (`artifact_id` 0) or
  read one artifact's Markdown/HTML reports as text
  (HTML source only, never rendered); refused for
  another commit's artifact.
- `files.read` result gains optional `archive`
  (`ArchiveListing`/`ArchiveEntry`, bounded ZIP central
  directory, names shown as stored minus control/
  direction marks, nothing extracted).
- `SkillInfo.plugin` doc semantics narrow (9c40a31
  audit); plan-approval option-id/label disambiguation
  in `ApprovalRequest` (behaviour, same shapes).
- Client mirrors: `types.ts` +29, `commandId.ts` read
  list gains `github.pr.guide.get`. Schema snapshots
  updated for the three new methods.

## Refs and parity honesty

Refs re-capture at `4dcaca7` dispatched from this lane
(six workflows: sidebar, r2, r4, r5, dock, v052; run ids
in the lane report). Expected 60 frames at 1280x820
under `parity/*/reference-4dcaca7/` with 7 manifests
naming `v1_rev` 4dcaca7, to be landed from reviewed
artifacts by a later run — not in this lane. Frames
most likely to differ from `reference-44e1640`: anything
showing the version/About, chat-card metrics (#2480),
composer queued tray, dock file preview, settings
Projects. `parity/*/reference-44e1640/` stays until the
new refs land; it is old-pin evidence, not current.

No parity number vs `4dcaca7` exists yet, and none vs
`44e1640` either. Last measured parity is vs
`reference-fa16153` (93.8376% mean / 93.1421% per-image,
48 frames) — an old pin, three releases back; do not
quote it against 0.5.8. Parity re-measure and Windows
zip refresh (build + bundled kokod naming) are owed
next runs, after refs land. Not release-ready: unsigned,
no device test of this pin.
