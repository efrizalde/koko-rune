# Find already-in-view no-scroll r58

Lane `feat/findpar-r58` off merge/r56 `891b5a6`.
Pin/refs `a29d4c6` (v0.5.2); find parity stands at
95.555 vs `a29d4c6` (r54 re-measure). Behaviour
first, per behaviors §6: already-in-view no-scroll
was owed since r50 landed third-down placement —
every jump re-placed third-down, stepping to an
already-visible match moved the transcript where v1
holds still.

## Audit

- v1 `useFindJump` (recorded r50, docs/find-r50.md):
  match slice already in view below the 56pt bar
  clearance and above the composer scrolls nothing;
  otherwise placed third-down, instant.
- Ours: known viewport always
  `scroll_key_center_at(FIND_ACTIVE_KEY, third-down)`.
  Rune still has no unless-visible anchored
  placement (`scroll_center_unless_visible_in` centres,
  which would trade the third-down gap back), but
  pinned Rune now carries
  `Tx::read_highlights_after_layout` — post-layout
  highlight geometry inside a named scroll viewport.
- Folded code-block expansion (the other §6 find
  item): our `code_block` paints every line, no fold
  exists to expand, so a match in code is always
  painted/keyed already. The gap there is v1's code
  fold itself, not find's expansion of it; not taken
  here, named below.

## Change

- `transcript::find_already_in_view(top, bottom,
  viewport_h)`: wholly at/below
  `FIND_BAR_CLEARANCE` (56) and at/above the viewport
  bottom (composer sits outside the transcript
  viewport, so that bottom is v1's
  above-the-composer edge). Taller-than-band matches
  never count as in view.
- `scroll_to_active(tx, viewport_h, reveal)`:
  known viewport queues
  `read_highlights_after_layout("transcript-scroll",
  [find-active])`; the callback — after the frame
  that paints the new active match, fold opened —
  scrolls nothing when in view, else queues the same
  third-down `scroll_key_center_at` as before.
  Unresolvable highlight (unmounted/elided) places
  unconditionally, as before. Unknown viewport keeps
  centre-unless-visible.
- `FindReveal::{Target, Local}`: the queued read
  carries its jump's identity (daemon target incl.
  generation, or seeded local index); a stale read —
  stepped again or bar closed before it landed —
  scrolls nothing. `jump_to_target` and the seeded
  `reveal_find` pass it through.
- Deviation named: placement now lands a frame after
  the active match first paints (the read is
  post-layout, its scroll request next frame), where
  the unconditional place landed same-frame. v1
  re-places from bounds up to three times, so a
  bounds-first reveal is its shape too; device feel
  unverified. In-view test uses the highlight's
  union rect, v1 its 24pt slice — a match wrapping
  past the bottom places where v1 might hold.

## Tests / parity

- Unit: in-view band edges (bar, bottom, above,
  taller-than-band, unknown viewport) + stale-reveal
  identity (generation, closed bar, local/target
  mismatch) in `jump_opens_fold_and_needs_older_page_like_v1`.
- Seeded find scene paints no jump, so seeded parity
  is unchanged by construction; find stays 95.555 vs
  `a29d4c6` unless the compare below says otherwise.

## Left (named, not hidden)

- Folded code-block expansion rides on v1's code
  fold, which the port does not paint at all (every
  line always shown); reasoning/tool raw-text
  painting, older-history paging (whole-transcript
  load) unchanged from §6.
- Not release-ready: unsigned, no device test.
