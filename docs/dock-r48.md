# Round 48 dock: split layout + word-diff (vs 7d6028d)

Lane `feat/dock-r48`, base origin/main `f28121a`.
Judge: v1 `7d6028d` `dock/SplitDiff.tsx`,
`dock/WordDiff.tsx`, `dock/diffPatch.ts`
(`splitRows`/`wordDiffSegments`/`hunkWordSegments`)
+ `diffPatch.test.ts`, read as text.

Gap found: the r47 diff tab persisted layout choice +
word-diff setting but `diff_patch_body` ignored both —
Side by side and Word-level changes were dead toggles.
Dock parity itself is at the text-AA floor (r46:
editor-dark 94.3066 whole, no geometry step left), so
this lane takes the owed behavior slice, not pixels.

Landed:

- `dock_rpc::split_pairs`: context pairs with itself,
  removal run pairs index-by-index with additions after
  it, shorter side pads blank (v1 `splitRows`).
- `dock_rpc::word_diff_segments`: token LCS (identifier /
  whitespace / single-char tokens), plain segments for
  rewrites (shared < 25% or whitespace-only sharing),
  empty, or >240 tokens (v1 cap + floor).
- Render: effective layout = thread choice over device
  default (v1 `effectiveDiffLayout`); split cells are
  gutter + sign + text per side with the borderLight
  hairline, per-cell line-comment click (old left, new
  right), blank pad cells keep row height; split row cap
  counts paired rows like v1. Word segments paint in
  both layouts: changed runs semibold on ink alpha 0.28
  (v1 `WordDiffText`), plain lines byte-identical path.
- Unit test mirrors v1 `diffPatch.test.ts` cases
  (changed token, reassembly, rewrite/overlong/empty
  plain, split pairing + uneven pad).

Measured: seeded dock scenes never open the diff tab and
default settings are unified + word off, so seeded snaps
are unchanged by construction — no Δ8 gain claimed;
dock stays 95.1386 mean / editor-dark 94.28 as tasked.
Eye-check: no seeded surface paints this body; visual
check owed on device/CI snap of a live diff tab.

Gate: local cargo build quota-blocked on this VM
(disk quota exceeded creating target, 12 lanes live);
`cargo fmt` clean locally, full fmt/clippy/test/snap
gate on CI for this branch (result in lane report).
Owed still: hunk stage/unstage control on hunk headers
(v1 `hunkAction`, needs daemon hunk-patch apply seam),
find-match row lighting in split, rich-markdown diff.
Not release-ready: unsigned, no device test.
