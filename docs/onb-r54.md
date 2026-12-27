# Round 54 onboarding/theme/dialogs: 0.5.2 release + StyleScene delta

Lane `feat/onb-r54` off `origin/main` `ed716f2`
(r53 merged). v1 delta `7d6028d` (v0.5.1) ->
`a29d4c6` (v0.5.2, 360 commits) read as text via
`gh api` (compare + contents), not run.

## Audit (onboarding/theme/whats-new/dialogs)

- WhatsNew: `WhatsNew.tsx`/`whatsNew.ts`/
  `releaseHistory.ts` unchanged; only
  `platform/releaseHistory.json` grew (+336, the
  0.5.2 entry on top, rest byte-identical) and
  `CHANGELOG.md` +87. `UpdateSurface.tsx` delta is
  an import-path rename only (`store.ts` ->
  `store.tsx`); update-surface host still owed whole.
- Onboarding: `StyleScene.tsx` +103/-32 is the real
  delta — Sidebar view segmented (Projects/Activity,
  nav `sidebarView`) as first comfort row, preview
  sidebar labels follow it (ACTIVITY/Working/Settled),
  and `ComposerPreview` draws the real composer
  shapes at miniature scale per shape.
  `TerminalSheet.tsx` +2 / `terminalSheetSpoken.ts`
  +12: spoken announcer only. `agentsStore.ts`
  +5/-4: sheet object hoist, no behaviour.
- Theme: only `theme/extractPalette.ts` — PNG
  unfilter perf (wasm rows + filter-0 fast path),
  same palette output; no rune consumer change owed.
- Dialogs: new `CloneProject.tsx` (117, clone into
  project — protocol/daemon slice, other lane),
  `CrashOffer`/`MergeBranch` spoken announcers
  (+16/+24 pure), `Dialogs.tsx`/`store.ts` clone
  kind wiring. `shell/startupRecovery.ts` (64) new
  recovery screen, shell lane.

Picked slice: **release history/version accounting
+ the StyleScene delta**, the bounded complete
onboarding/whats-new remainder.

## Landed

- `assets/release-history.json`: v1 `a29d4c6`
  `releaseHistory.json` verbatim (0.5.2 Stable
  2026-12-27 first, 82-update summary + links;
  0.5.1 second). `APP_VERSION` 0.5.1 -> 0.5.2, so
  What's-new shows the 0.5.2 notes once on upgrade
  from 0.5.1 (unit-tested), Settings > About paints
  0.5.2, report/crash drafts carry 0.5.2. Bundled
  kokod pin stays `7d6028d` — pin/refs bump is the
  measure/deliver chase, not dressed up here.
- Onboarding Style: Sidebar view segmented
  (`onboarding-sidebar-view`, Projects/Activity)
  first in the comfort card, writing the sidebar's
  own `projects_ui.view` (v1 nav `sidebarView`,
  session state, not a device pref); preview
  sidebar header/rows switch PROJECTS/koko/
  toco-app-v2 <-> ACTIVITY/Working/Settled.
- Preview composer is now the real shape per pick
  (`onboarding-composer-preview-{attached,flat,
  legacy}`): attached pill (radius 11, square
  bottom-right) + hanging tab, flat fully-rounded
  bordered pill + plain footer, legacy one card
  (radius 15) with add/stash/Ask/send in the footer;
  placeholders, plus/send, lock Ask chip, interaction
  glyph, context ring, Claude/High in v1 order.
  Joint SVGs paint as square corner + tab fill.

## Still owed (honest)

- Update-surface host, CloneProject dialog,
  crash/merge/terminal-sheet spoken announcers,
  startup recovery screen, onboarding probes/import
  polling, theme image backdrop paint + fonts.
- Seeded onboarding parity scenes: sidebar-view row
  + preview composer change that paint; no new v1
  ref frame at `a29d4c6`, no parity number claimed.

Not release-ready: unsigned, no Grope device test.
