# v1 reference captures at `a29d4c6` (v0.5.2)

Pin chase `7d6028d` ->
`a29d4c69c679027fd5a746fcc98b6c1097970745` (koko main,
360 commits past `7d6028d`, v0.5.1 -> v0.5.2,
re-verified latest main at lane start 2026-12-28).
Bundled kokod pin (`src/bundle.rs` `KOKOD_PIN`,
`.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`) and the five refs workflows +
`tools/refs/` harness retarget to a29d4c6 on
`feat/pin-a29d4c6` (trigger branches
`[main, feat/pin-a29d4c6]`, cache key
`refs-addon-a29d4c6-v1`, artifact names
`*-refs-a29d4c6`, `reference-a29d4c6/` dirs,
`.gitignore` whitelist added up front). Spot-checked at
the new rev: workspace version 0.5.2, package `koko`
bin `kokod` still `crates/koko/src/bin/kokod.rs`,
`PROTOCOL_VERSION` still 1. The 360-commit delta itself
(UI/behaviour/RPC changes, release-history, seed/APP
versions) is not ported by this pin lane; it is owed
as delta lanes judged against these captures. Parity vs
`7d6028d` refs (96.4069 mean / 96.0898 per-image, r53)
was stale-pin from that lane on; captures below are
filed and re-measured vs a29d4c6 in r54.

## r54: all 48 frames filed + first exact measure vs a29d4c6

All five refs workflows success on feat/pin-a29d4c6
`933c575`, 2026-12-28 — refs-sidebar 52179664300,
refs-r2 52179664307, refs-dock 52179664235,
refs-r4 52179664268, refs-r5 52179664255. Filed all
48 frames (24 light + 24 dark, 1280x820: sidebar 2,
transcript 2, composer 4, dock 14, r4 12, r5 14) +
6 manifests + READMEs under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-a29d4c6/`
from those reviewed artifacts (lane feat/refs-r54 off
`933c575`). Every manifest carries
`v1_rev a29d4c69c679027fd5a746fcc98b6c1097970745`.
Koko main re-verified still `a29d4c6` at filing.
Eye-checked sidebar-light and dock-editor-dark old vs
new side by side, plus onboarding-light and
settings-general-dark new frames: correct surfaces,
no partial or wrong-surface frames. Denominator
caveat: the 48 seeded frames do not cover the new
a29d4c6 surfaces (repo clone, Storage worktrees,
sidebar worktree groups, startup recovery, ...);
those need seeded scenes + refs in the delta lanes —
this measure does not cover them.

Hash/pixel proof vs `reference-7d6028d/`: 12 frames
byte-identical (sha256: schedules, settings-accounts,
settings-agents, settings-general, onboarding, both
themes, plus settings-appearance-light and
machines-light); 6 more differ by 1-14 pixels with
zero pixels past Δ8 (settings-appearance-dark 1px,
machines-dark 2px, tasks 1px/theme, palette 14px/
theme at max channel delta 5-7 under the overlay);
the remaining 30 frames differ only at one spot,
y177-180 x101-108 in the sidebar (12-15px, 12-14px
past Δ8, max delta 12-16 — a subpixel AA shift by
the Pals row, eye-invisible in the zoomed crop, no
content change). No seed-age label tick this time.
So the 360-commit delta is snap-invisible in the
seeded scenes; its real surfaces are the unseeded
ones named above, owed as delta port lanes.

First exact measure vs a29d4c6 refs, Δ8/255
whole-frame 1280x820, 48 frames, per-frame 2dp,
18 surfaces, `cargo run -p xtask -- compare` per
frame. Seeded snaps from CI 52179664304 linux
`snaps` artifact at `933c575` (linux success;
windows job still running at measure time; 127
scenes; code head `2b0d2b8` under the pin commit,
this lane changes no app code). Method cross-check
first, same snaps vs `reference-7d6028d/`:
96.4077 / 96.0904 — not the r53 96.4069 / 96.0898,
because these snaps are the newer merged code
(`2b0d2b8` vs r53-measure snaps at `30fb2c9`):
46 of 48 frames score identically to r53, only
find moved (95.71 -> 95.73 light, 95.37 -> 95.38
dark), which accounts for the whole +0.0008 /
+0.0006. Method itself reproduces.

- **18-surface mean 96.4077% — 3.5923 behind**
- **per-image mean 96.0904% — 3.9096 behind**
- worst surface dock 95.1386, find 95.5550
  (95.73/95.38), projects 95.6700 (95.84/95.50),
  transcript 95.7250 (95.89/95.56), terminal
  95.7500 (95.96/95.54), settings-general 95.8150
  (95.94/95.69), settings-appearance 96.1250
  (96.19/96.06), picker 96.2750 (96.42/96.13),
  palette 96.3300 (96.47/96.19), requests 96.5900
  (96.72/96.46), machines 96.5950 (96.71/96.48),
  onboarding 96.5950 (96.96/96.23), schedules
  96.6750 (96.85/96.50), settings-agents 96.8050
  (96.99/96.62), settings-accounts 96.9650
  (97.05/96.88), tasks 96.9850 (97.07/96.90),
  sidebar 97.7300 (97.83/97.63), composer 98.0150
  (98.12/97.91).
- dock tabs light/dark: changes 95.34/94.95,
  history 95.14/94.66, files 95.94/95.55,
  editor 95.06/94.28 (worst frame
  dock-editor-dark), pulls 95.32/94.92,
  previews 95.64/95.21, notes 95.19/94.74.
  Best frame composer-draft light 98.12.

Every frame scores identically at 2dp vs the
a29d4c6 refs and vs the 7d6028d refs on the same
snaps (96.4077 / 96.0904 both) — the ref-frame
pixel moves above are below 2dp. No Rune change in
this lane, no regression or improvement claim
beyond the find-frame move already merged in r53.
Eye-checked worst frame dock-editor-dark, a29d4c6
ref vs Rune snap side by side: same layout/content,
residual is the text-AA floor (`docs/text-aa.md`),
literal 100 not promised. Pin-labelled a29d4c6,
latest koko main at filing. Not release-ready:
unsigned, no Grope device test of an a29d4c6-pin
build; windows zips at the new pin still owed from
the first green windows CI at/after `933c575`.
