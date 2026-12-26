# Round 37 dock notes parity (vs 6b5042c refs)

Lane `feat/dock-r37`, base main `9112cb4`.
Judge: v1 `6b5042c` (v0.5.0) dock reference captures
from refs-dock CI run 51849331467 (artifact
`dock-refs-6b5042c`, not yet filed under `parity/`).
Seeded local snaps, Δ8/255 whole-frame 1280x820 plus
dock region x726-1280. Whole-frame numbers carry the
sidebar Pals section v1 added at 6b5042c (pals lanes
own it; not touched here), so the dock region is the
lane's measure.

Baseline (base snaps): notes light 92.40 whole /
96.80 region, notes dark 89.42 / 96.33 — worst dock
region after editor-dark. Eye vs the 6b5042c ref:
v1 notes rows gained an author prefix (`You · …`),
section counts (`Pinned 1`, `Recent 3`), category
sections, and stale/undated snippets
(`packages/koko-client/src/notesHistory.ts` +
`apps/gpuix/src/dock/Notes.tsx` at 6b5042c); ours
still painted the 3a8730e shape.

Landed: `NoteRow` parses `created_by_thread`,
`category`, `stale.path`, `undated`; `notes.list`
`history_since` rides `DockData::Notes` into the
dock. Notes pane paints section counts (every note
in the section, not only rows shown), category
sections in v1 order (Preferences / Decisions /
Conventions / Gotchas / Other / Undated; all-Other
keeps the single `Recent` run), author prefix, and
stale (`May be outdated · {file} changed` + warning
dot) / undated (`Undated, before {Mon D}`) snippets.
Seeded scene paints `You · …` with counts 1/3.

Owed: author naming for agent-written notes — the
dock holds no thread list, so a writing thread reads
`An agent` (v1's unknown-thread word); Coordinator /
thread-title naming needs a thread feed into the
dock. Unknown categories fold into Other (v1 drops
the group). `monthDay` reads the date as written,
no viewer-timezone shift.

Measured (Δ8 whole / dock region, base -> lane):
notes light 92.40/96.80 -> 92.64/97.35, notes dark
89.42/96.33 -> 89.70/96.97. Dock mean (14 frames,
region) 97.73 -> 97.82. All other dock frames
byte-score-identical to base (changes 92.89/89.98,
history 92.73/89.72, files 93.52/90.66, editor
92.70/89.39, pulls 92.89/90.02, previews
93.21/90.27 whole-frame). First cut centred the
author/snippet row and measured worse (notes region
96.68/96.20); labels on the old 19.5 line box fixed
the baseline. Eye-checked notes light/dark vs the
6b5042c refs: counts, author prefix and rows land
on the reference; remaining whole-frame loss is the
sidebar Pals section plus text AA.
Not release-ready: unsigned, no device test.
