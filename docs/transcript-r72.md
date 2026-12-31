# Transcript (r72)

v1 judge: `4dcaca7` v0.5.8. Owed from
`docs/transcript-r71.md`: details leftovers,
TableBlock copy menu, retry countdown, structured
tool bodies, math/mermaid/svg, footer glyph wiring,
code wrap toggle, send-failed card.

## Gap fixed this lane

The code-fence wrap toggle. Before this lane the
header wrap glyph was a dead icon: no press, no
state, body lines always truncated. Ported from v1
at `4dcaca7` (`CodeHeader`/`CodeChunk` in
`apps/gpuix/src/transcript/markdown.tsx`, the code
row in `apps/gpuix/src/Transcript.tsx`,
`IconButton` active in `apps/gpuix/src/kit/`):

- Desktop code starts unwrapped (v1 comment:
  horizontal scrolling preserves long lines); the
  toggle flips per-fence reader state keyed by
  content (language/body lengths + FNV hash, the
  details row-state shape, now shared as
  `content_key`) in `State.code_wrap`
  (`src/main.rs`, additive field + default only),
  threaded through `block_el` from `turn_el` and
  through nested details bodies.
- Wrapped body lines soft-wrap (v1 `softWrap`);
  unwrapped lines keep truncating, since v1's
  horizontal scroll in the native code node is not
  ported yet. Header geometry is unchanged (the
  seeded 14px glyph box), so the default paint is
  byte-identical to before; the toggle gains role,
  the v1 words (`Wrap lines` / `Disable line
  wrap`), and the active state (accent glyph on
  the `selected` accent tint, 0.16 dark / 0.11
  light).
- Preview surfaces (`markdown_el`) carry no row
  state, so there a fence paints unwrapped and the
  toggle has no press, named here, not faked.
- Diff fences are untouched: v1 gives them their
  own header (`InlineDiffHeader`, wrap starting on)
  which this port does not paint yet.

Test: `code_wrap_key_follows_v1` (key stable for
the same fence, distinct by language/body, never
colliding with a details key).

## Verification, honestly

- `cargo fmt` on the touched files.
- `cargo clippy --tests` ran 900s and timed out
  still checking dependencies on this 1.5-CPU box
  with 12 lanes parallel; it never reached this
  crate, so no clippy verdict (and no base clippy
  errors) can be reported from it. A follow-up
  `cargo check --tests` (600s timeout) likewise
  never finished and was killed. CI is the final
  judge; CI green is not claimed.
- `ohmyrust audit`: 1 pre-existing error outside
  this slice (`src/settings.rs:9628`
  PROD_UNWRAP), 192 warnings repo-wide; the one
  warning this lane first introduced
  (RAW_BOOL_PARAM on a label helper) was removed
  by inlining the label.
- No seeded parity frame toggles wrap, and the
  default paint is unchanged, so no parity number
  moves or is claimed.

## Remaining, exactly

- Code leftovers: unwrapped horizontal scroll,
  the 24px `IconButton` hit box (glyph 13, radius
  8) for wrap/copy, Enter/Space on the toggle,
  diff-fence header with wrap-on default, Show
  more/less chunking (`CodeMore`), run-in-terminal
  action.
- Everything else from r71's remaining list
  stands: details mid-line lifting/streaming
  tag-strip + preview toggle + keyboard, TableBlock
  copy menu, retry live countdown, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
- Base clippy errors: unknown from this lane
  (clippy timed out in dependencies, above); the
  ohmyrust base error is `src/settings.rs:9628`
  PROD_UNWRAP.
