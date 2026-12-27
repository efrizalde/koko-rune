# Round 49 dock parity: AA floor re-verified (vs 7d6028d)

Lane `feat/dock-r49`, base origin/main `53e4a79`.
Koko main re-verified `7d6028d` = pin/refs/bundled
kokod at lane start, no chase owed. Judge:
`parity/dock/reference-7d6028d`, Δ8/255 whole frame
1280x820, seeded CI snaps from main run 52050807520
(`f28121a`; r48 merge changed no dock paint, dock
mean reproduces the r48 lane number exactly).

Base reproduced: dock mean 95.1383 over 14 frames,
editor-dark 94.2760 worst (60079 fails), then
history-dark 94.6630, notes-dark 94.7444,
pulls-dark 94.9163, changes-dark 94.9506.

Why re-audit: editor-dark sat at 94.3066 in r46 and
94.3086 at the aa-mono r47 base, then the aa-sweep
r47 Rune pin + HintedRgb contrast/dark-end fit
(`91ed451`) traded ~320 editor-dark fails for the
global gain. Editor ink (plain dim 0.94 dark /
alpha 0.985 light, syntax slots) was tuned before
that pin, so a dock-local ink re-fit was the one
untested lever. It does not pay:

- Ink-scale sim on current editor frames, code
  region x786+ y100+, gutter, tab strip and whole
  dock region, both themes: k=1.0 sharply optimal
  everywhere (dark code 15413 fails at k=1.0,
  17411 at 0.98, 18205 at 1.02; light code 10884
  at 1.0). Gamma steps likewise worse both ways.
- Integer shift sim on the code region: (0,0) best
  both themes, +-1px costs ~19k fails.
- Flat-flat audit, all 14 dock frames: zero pixels
  where both ref and ours are locally constant yet
  differ past Δ8 (threshold 30) — no token, fill or
  border step left anywhere in the dock.
- Top fail rows on every tab are dense text rows;
  no rule/border/card row spike. Top exact
  colour-pair fails are LCD-fringe/AA edge colours,
  none above 125px.
- Eye-checked editor/history/notes/pulls dark
  side-by-side vs refs: layout, content, ages,
  counts and classification match; residual is
  stem solidity/fringe (docs/text-aa.md).

Conclusion: dock is at the text-AA floor under the
current Rune pin too. No paint change shipped —
an unmeasured tweak would be exactly the slop the
parity rules forbid. The remaining editor-dark gap
is Rune-vs-v1 AA (grayscale/HintedRgb stems vs v1
LCD subpixel), a framework-level lever, not a
dock-local one; tab-icon size (r46) and ink re-fit
(this lane) are both measured dead ends.

Gate: docs-only lane, no app code touched; fmt
check clean, ohmyrust audit run on the worktree.
Not release-ready: unsigned, no device test.
