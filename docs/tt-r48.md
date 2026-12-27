# Transcript/terminal r48 (fence theme vs 7d6028d)

Base `f28121a` (origin/main, r47 merged). Ref pin
`7d6028d` v0.5.1. Transcript 95.725 (95.89/95.56),
terminal 95.75 (95.96/95.54) surface means at r47.

## Audit

Eye-checked transcript/terminal light+dark vs
`reference-7d6028d` (CI 52049780056 snaps at
`d846233`, reproduced exact: transcript bad
43129/46556, terminal 42434/46799, Δ8/255
1280x820). Bad-px tiles outside the shared sidebar
are all text rows; no geometry/ink step left on
either surface — residual is the shared text-AA
floor (docs/refs-r46.md, docs/term-r47.md), so no
layout px chased.

The one real defect in scope was the owed item
from docs/aa-mono-r47.md: transcript code-fence
`highlight` ignored its `Tokens` (`let _ = t`) and
painted GitHub-light hues (keyword #d73a49, string
#0326a5, fn #6f42c1, type/number #005cc5) on the
dark code background too. v1's markdown theme is
the same githubSyntax Primer slots as the editor,
so dark fences were simply the wrong palette;
color themes were ignored as well. Seeded dark
frames show no fence, which is why parity never
caught it — real dark transcripts did.

## Change

`fence_palette(t)` in src/transcript.rs: dark
takes the Primer dark slots (keyword #ff7b72,
string #a5d6ff, fn #d2a8ff, constant #79c0ff, the
dock editor's dark slots verbatim); a color theme
takes its syntax slots contrast-floored exactly
like the dock editor; light keeps the existing
hues byte-for-byte (the seeded light fences in
transcript-top/work measured those). One unit
test pins light and dark palettes.

## Measured

CI `52051928313` linux green at `4affe96` (fmt +
clippy `-D warnings` + workspace test + snaps 111;
windows in progress at record time, no windows
claim; local cargo hit the shared disk quota, CI
is the gate). Snaps from that run vs the r47
merged base snaps: transcript and terminal frames
byte-identical, every frame byte-identical except
five pal clock scenes (wall-clock seed). Δ8 vs
`reference-7d6028d` therefore unchanged, not
assumed: transcript light 95.8909 (43129 bad px),
dark 95.5644 (46556), surface 95.725; terminal
light 95.9571 (42434), dark 95.5413 (46799),
surface 95.75. No parity gain claimed; the claim
is dark/color-theme fences now paint v1's palette.
Eye-checked transcript-dark and terminal-dark vs
refs: v1-like, no breakage.

## Left (named, not hidden)

- Fence classification is still the tiny tint
  (keyword/string/fn/type/number); v1's full
  semantic classes (comment/entity/property) are
  not ported to fences, and no seeded dark fence
  frame exists to measure against.
- Reading-row first jump, closing-find restore,
  third-down placement, folded code, local dates,
  Ctrl+2 / Ctrl+Shift+- keyChar (docs/term-r47.md).
- Not release-ready: unsigned, no device test.
