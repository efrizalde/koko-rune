# r94 transcript — inline code metrics

Gap vs koko v1 pin `4dcaca7` (v0.5.8), rich-bottom
frame (transcript 94.15% light / 94.17% dark): the
inline-code chip painted prose-sized mono. Measured
on the light ref, `orders_cas_conflict_total` ink is
x538-730 inside a chip x531-737; the port painted
ink x532-739 in a chip x526-744 — glyphs ~15px too
wide, crowding the words around the chip. (The
frame's other big offset, the composer row pushing
the tail up, is the composer lane's; edited-card
weights already match v1's 600 header.)

v1 evidence: `apps/gpuix/src/transcript/kit.tsx` at
`4dcaca7` sets `TEXT.size` 14 and `CODE.size` 13;
`apps/gpuix/src/native/markdown.ts`
`transcriptMarkdownStyle` sets
`inlineCodeSizeRatio: codeSize/textSize` (13/14) and
`inlineCodePaddingX: 5.6`. The port's `parse_inline`
used size 14.0 with bg pad 5.0.

Port (`src/transcript.rs` only): the code span is
`.mono().size(13.0).bg(t.code_bg, 5.6)`. Preview
surfaces share `parse_inline`, so they shrink the
same. Rune's `bg_pad` is paint-only expansion, so
v1's in-flow 5.6px padding advance is still not
reserved — the chip's left edge still sits over the
preceding space; that is a substrate gap, named not
hidden. Scroll code untouched.

Test: `inline_runs_parse_code_bold_italic_link_strike`
now asserts the code span's size 13.0 and bg pad 5.6.

Residual transcript gaps: fences inside quote/list
prefixes, nested lists, indented code blocks, link
reference definitions painting as prose, inline-code
padding advance (above).

Measured: CI snap (run 53288657566, linux green:
fmt, clippy `-D warnings`, workspace tests, snap
capture) scored Δ8 vs `reference-4dcaca7`
rich-bottom: light 94.1463 -> 94.1540, dark
94.1681 -> 94.1724 (base = main 8decc2a CI snap,
run 53275200385). Chip now x525-730 vs ref
x531-737 — width matches, left edge still ~6px
early from the unreserved padding advance above.
