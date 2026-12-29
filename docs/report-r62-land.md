# Report: r62 settled lanes + pin fa16153 landed — 2026-12-29

Landing-only stage (no new r62 lanes spawned; 12-worker
swarm is for fresh rounds, this run names that plainly).
Latest koko main re-verified `fa16153` (v0.5.5) at start
and mid-run; pin/refs/bundled kokod chased e8bec33 ->
fa16153 (delta audit: `docs/refs-fa16153.md`, 106
commits, NOT version-only).

## Land (main, pushed incrementally)

- `db8e4d2`/`8cd37e5`/`c80d57f` merges: r62 diff-audit
  (stage picked diff lines), notes-keys (rebindable tab
  cycle), proto-fields (exact events.lagged decode) —
  clean merges off dde819c.
- `d9ed7d7` pin chase fa16153: KOKOD_PIN + CI checkout,
  APP_VERSION 0.5.5, release-history verbatim (51
  entries), refs workflows/scripts/README/bundled-kokod
  doc, .gitignore whitelist.
- `486996a` clippy fix: `HunkPick` enum replaces
  `line_pick: bool` in dock `act_on_hunk` (linux CI red
  on fn_params_excessive_bools, root-caused).
- `859c0ea` refs TS harness dirs -> reference-fa16153
  (first refs-r2/r4 runs failed at manifest step because
  TS wrote reference-e8bec33; fixed, re-triggered).
- `beab52f` 48 fa16153 reference frames landed
  (parity/{composer,transcript,sidebar,dock,r4,r5}/
  reference-fa16153 + manifests; 14/48 byte-identical to
  e8bec33 frames, 34 differ — delta paints).
- refs-v052 at fa16153: light 6 frames captured, dark
  failed `clean never appeared` (run 52563719382),
  rerun dispatched; v052 frames not yet landed.

Main-tree note: ~/workspace/koko-rune detached f2d8635
with 67 deleted reference-e8bec33 files was left
untouched; work done in fresh worktree
~/workspace/koko-rune-merge-r62 off origin/main. The
deletions look like a cancelled pin-move; e8bec33 frames
remain on origin/main, nothing discarded.

## Parity vs reference-fa16153 (48 frames)

Seeded snaps from CI 52563719349 linux `snaps` artifact
(head 859c0ea) vs the 48 fa16153 frames, Δ8/255
whole-frame 1280x820, per-frame 2dp, 18 surfaces (dock
one surface, composer draft/model-picker separate) —
same method as r58/r59 (validated: composer draft-light
98.24 and settings-general 95.845 reproduce prior
values exactly where frames did not move):

- **18-surface mean 93.8376% — 6.1624 behind**
- **per-image mean 93.1421% — 6.8579 behind**
- worst requests 86.1800 (dark 84.60 worst frame),
  transcript 88.5950, find 88.6300, projects 88.6700,
  dock 91.0557, terminal 91.6200, palette 93.3800,
  sidebar 93.8650; best composer-draft 98.1350
  (draft-light 98.24 best frame), tasks 97.0200.

The drop from 96.4853/96.1965 (vs reference-52d4680,
stale label) is real v1 movement, eye-verified:
fa16153 started-chat composer is single-row (no tray
row: Ask/model chips gone from the frame), Rune still
paints the old two-row composer — that alone hits
sidebar/transcript/dock/requests/find/projects frames.
Plus next-turn model in thread lists, thread-details
titlebar icon/divider, own-message tint, swarm deck.
Residual glyph AA remains under that. Literal 100
unreachable. Behavior gaps beside the number: the whole
fa16153 desktop delta (docs/refs-fa16153.md backlog) is
audited, not ported; bundled kokod IS fa16153 so daemon
behavior ships, Rune UI for it does not yet.

## CI / zips

Linux green on 486996a and 859c0ea (fmt, clippy
-D warnings, tests, no-JS/TS/Python gate, 157 snaps).
Windows (bundled kokod fa16153 build + embed + package
+ smoke + installer test) still running at report time
(run 52563719349, head 859c0ea; windows job ~75min
historically). Zips refresh from that run's
koko-windows artifact once green; until then on-disk
zips stay the stale Dec 28 a0fed24 build (bundled kokod
52d4680, unsigned) — do not send as fresh.

## Next stage

1. Windows green -> refresh both zips, verify single
   zip = exactly koko-rune.exe with fa16153 pin string
   inside, installer ships sibling kokod.exe, unsigned.
2. Land v052 fa16153 frames when rerun settles.
3. Fresh 12-worker round: 9 unlanded r62 lanes
   (browser-setup, composer-hover, pal-stop, pal-token,
   sidebar-wide, ssh-ui, terminal-query, theme-import,
   usage-layout — all still at dde819c, rebase first)
   + fa16153 delta slices (composer single-row first —
   biggest parity lever, swarm deck, next-turn sidebar
   model, own-message tint, provider startup status,
   show-window chord, daemon-version rail warning,
   agent-providers revamp, history message search).
4. Behaviors-left top: fa16153 delta above, Usage page
   layout, snooze Undo toast, Settings Skills live
   skills.list, v052 dark capture flake.

Not release-ready: unsigned, Grope device + scroll
retest pending.
