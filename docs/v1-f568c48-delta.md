# v1 delta `04b022b` -> `f568c48` (v0.4.5)

Audited 2026-12-25 via GitHub compare API:
`04b022b1c907021d032c49e50e300ce0875c1948` ->
`f568c48a088ddc6cb621a058edb413df64563601` (koko main,
merge PR #1763, re-verified main at lane start
2026-12-25 07:53 WIB). 113 commits, 219 files,
+8383/-864, PRs #1716 + #1728-#1778 (45 merges).
No version change — stays 0.4.5, seed version
strings do not move. Bundled kokod pin moves to
f568c48 in this lane (`src/bundle.rs` `KOKOD_PIN`,
`.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`). Parity refs stay labelled
`04b022b` until the f568c48 re-capture lands
(`feat/refs-f568c48`, `docs/refs-f568c48.md`); no
parity number in this lane is vs f568c48.

Counts by category (45 merged PRs): desktop 17,
daemon/drivers 14, mobile-only 10, client/protocol
3, docs/security 2 (one PR spans pdf desktop+mobile).

## Desktop-visible (delta-port-owed unless noted)

- #1716 in-app PDF viewer: new dock `PdfPreview.tsx`
  (+296), daemon `thread_pdf.rs` + embedded
  `viewer.html`. Rune dock previews have no PDF
  surface — owed, largest single delta.
- #1732 image markup labels: numbered markers, text
  labels, select/move marks (`imageMarkup.ts`,
  `ImageMarkup.tsx`). Rune image preview/markup —
  owed.
- #1744 + #1763 diff line comments: follow queued
  comments across renames; turn comments marked
  stale when later turns change their lines
  (`diffComments.ts` + tests). Rune dock diff
  comments — owed (stale recheck needs turn model).
- #1735 excerpt anchor jump: notes anchor saved
  excerpts to their message, jump carries full pin.
  Rune notes/dock — owed.
- #1737 window title status: opt-in toggle prefixes
  native title with Working / Needs approval / Needs
  your input + thread + project (`windowTitleModel.ts`
  pure half). Rune sets no native title and has no
  toggle — owed (pure model is the easy half).
- #1762 thread status labels: status glyph gets
  words (`statusLabel.ts`, glyph precedence) as
  tooltip/accessible name/description. **Ported in
  this lane** (pure fn + row label; rune `El` has no
  separate a11y description/tooltip, so words ride
  the row label — named deviation).
- #1738 plain-field edit menu: raw fields get the
  edit menu (`kit`). Rune `edit_menu.rs` exists —
  check plain fields covered, owed verify.
- #1756 stash quote chips: quote chips survive the
  prompt stash. Rune composer stash — owed.
- #1760 keyboard: Rename + area cycling rebindable
  (bindable-command count test). Rune settings
  keyboard — owed.
- #1754 toast announcer: toasts spoken via live
  region, identical stable-id re-shows re-speak.
  Rune toasts — owed (a11y only).
- #1741 diagnostics ingress loss: queue output loss
  shown in pump rows. Rune diagnostics — owed.
- #1739 pulls mergeability: known merge state kept
  through unknown reads. Rune dock pulls — owed.
- #1750 reconnect: hidden idle thread subscriptions
  paused (`setPaused` fixtures). Rune daemon client
  subscriptions — owed.
- #1730 theme accent: waves + compaction marks drawn
  in theme accent. Rune theme paint — owed, small.
- #1745/#1764 math: display formulas with spaces in
  delimiters; bare TeX environments typeset
  (`mathText.ts`). Rune markdown math — owed.
- #1733 text direction: fenced code kept out of
  prose direction. Rune transcript RTL — owed.
- secretCatcher move: composer copy gutted (-224),
  logic now `packages/koko-client/src/secretCatcher.ts`
  (+224). Behaviour same; rune `secret.rs` no-op
  unless wording changed — verify on port.

## Daemon / RPC (ride the kokod pin; client owed noted)

- Protocol: `methods.rs` +58 — `threads.create`
  gains interaction mode (#1770 Plan/Debug create,
  applied on new thread); project-roots preview/
  root-issue snapshots grow (#1734/#1755 folders).
  Rune client: create-mode + folder fields owed.
- #1734/#1755 project folders: commit history read
  in a project folder; existing project added as
  folder (`Folders.tsx` +106 desktop half). Rune
  projects/dock history — owed both halves.
- #1776 settle stop hook: settled thread's processes
  stopped when project asks. Daemon-side, pin.
- #1778 GitLab MRs closing an issue shown
  (`github.rs` +376). Rune pulls surface — owed
  display half.
- #1767 command-history secret masking: secret-like
  command text never stored. Daemon-side, pin.
- #1765 hunk staging: files whose paths git quotes
  or pads stage correctly. Daemon-side, pin.
- #1771 pull follow quota: followed reads kept out
  of last quota slice. Daemon-side, pin.
- #1740 queue: unanswered steers settled when turn
  fails/stops. #1769 limit-reset continuation retry
  bounded. #1768 event-pump panic quarantine.
  #1743 login refresh Stop queues held input.
  #1731 discard read-only untracked files.
  All daemon-side, ride the pin.
- Drivers: #1742 ACP idle-timeout env pin wins over
  setting; #1766 ACP resume replay-silence fails.
  Daemon-side, pin.
- Client: #1747 wake-late heartbeat tick gets short
  resume probe. Rune daemon client — owed check.

## Mobile-only (skip, no desktop surface)

#1736 preview console panel, #1746 settle/reopen
Undo toast, #1748 terminal explain-from-draft,
#1749/#1753 excerpt anchor + seq jump (mobile half;
desktop half #1735 above), #1751 custom snooze
time, #1757 large seeded text fold chip, #1758
prompt-link drafts, #1761 side-chat entry,
#1774 armed harness-switch lapse. PDF mobile half
of #1716 likewise skipped.

## No-op

#1728 changelog theme-settings notes for 0.4.5;
#1752 gitleaks generated-bundle fingerprint.

## Refs re-capture

Established pattern, done on `feat/refs-f568c48`
(off this branch): five `refs-*.yml` workflows +
`tools/refs/` harness retargeted 04b022b -> f568c48
(full sha in capture scripts, `reference-f568c48/`
dirs, cache key `refs-addon-f568c48-v1`, artifact
names, trigger branch `feat/refs-f568c48`), plus
`docs/refs-f568c48.md` stub. Push triggers all five
captures; PNGs + manifests land back in the repo
from reviewed artifact download, then parity is
re-measured vs f568c48 and old `reference-04b022b/`
dirs retire in a separate commit. Until then every
parity number stays labelled vs 04b022b refs.

Addendum 2026-12-25 08:15 WIB: koko main moved again
during this lane, f568c48 -> `7897521` (+17 commits,
32 files: #1759 archive/office open guard, #1779
tab-cycling rebindable, #1777 locate missing main
folder). This lane's pin/refs target f568c48 as
assigned; the 7897521 chase is owed next heartbeat
and f568c48 must not be presented as latest main.
