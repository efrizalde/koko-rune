# Round 23 dock geometry/ink (vs 04b022b refs)

Lane `feat/dock-r23`, base origin/main `2f2330e`.
Latest koko main re-verified `04b022b` (v0.4.5) at
lane start, mid-lane, and end; no chase owed.
Seeded snaps Δ8 whole-frame 1280x820, light/dark,
against `parity/dock/reference-04b022b`. Base is the
committed parity snaps (= r20 lane numbers exactly);
lane snaps are CI 51633849608 linux `snaps` artifact
(local build starved under parallel-lane load and a
transient disk-quota error, so measurement ran
through CI; guard frames editor/changes/files came
back byte-identical scores, confirming equivalence).

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 94.8749/94.0669 | 94.8749/94.0669 |
| dock-history | 94.8343/94.3444 | 94.8377/94.3478 |
| dock-pulls | 94.9392/94.5855 | 94.9719/94.6265 |
| dock-changes | 95.0605/94.6536 | 95.0605/94.6536 |
| dock-previews | 95.1737/94.7417 | 95.1737/94.7604 |
| dock-notes | 95.5437/95.1508 | 95.5517/95.1586 |
| dock-files | 95.6096/95.1595 | 95.6096/95.1595 |

Dock mean (14 frames) 94.9099 -> 94.9181;
bad px 747963 -> 746755. No frame below base.

Eye first: dock already v1-like side by side on
editor/history/pulls/previews; band/pair diff found
the fixable deltas were 1px geometry and two ink
tones, not layout. Editor residual remains text
AA/LCD fringe plus the shared sidebar/transcript/
composer columns in frame.

Landed, measured:

- **Pulls kind segmented track sat 1px low.** Ref
  track y105-128, ours y106-129 at mt-3 (r20's mt-3
  note claimed the ref rows; the committed snap
  still sat low). mt-4: pulls +0.0327/+0.0410.
- **Notes thread-note card 1px too wide.** Ref card
  x742-1262, ours x742-1263. Container px8 ->
  pl8/pr9 (both the seeded field and the saved-note
  branch): notes +0.0080/+0.0078.
- **History lane past the HEAD node is translucent.**
  Ref lane core #71864e light / #bfd492 dark is the
  HEAD ink at ~0.81/0.84 over the pane; the node
  fill and interior line stay solid. Lane segments
  take the alpha, node unchanged: history
  +0.0034/+0.0034.
- **Artifact card fill, dark only.** Ref dark card
  #1b1b1a, wash 0.035 painted #1d1d1d; explicit
  hue: previews-dark +0.0187. Light explicit
  #e9e8e2 measured worse (-0.0035, text fringe over
  the card) and was reverted to wash in `ad344dc`;
  previews-light back to base exactly.

Gate: CI 51633849608 linux success (fmt --check,
clippy `--all-targets -D warnings`, workspace tests,
no-JS/Python gate, snap capture); windows job still
in progress at lane end. ohmyrust audit 0 errors
(56 pre-existing warnings repo-wide). Eye-checked
CI pulls-light snap vs the 04b022b ref: v1-like,
kind track on the ref rows, no clipping. Not
release-ready: unsigned, Grope device test zero.
