# Find third-down placement r50

Lane `feat/find-r50` off origin/main `3e9c4c7`
(r49 merged 96.4069/96.0898 vs koko `7d6028d`,
find 95.5400). koko pin `7d6028d`; v1 judge read
as text at that pin: `find/useFindJump.ts` +
`find/FindBar.tsx` (`FIND_BAR_CLEARANCE = 56`).

## Audit first

Palette basics checked against the r49 owed list:
next-attention newest-first within tier and the
browse slice already sort by `updated_at` desc
(`rest.rs` palette rows + attention order) — that
owed line is stale. Sessions filter chips/provider
marks/machine scope and split-past-two remain, all
larger than a basics slice. Find's perennial owed
item (named every round r39–r49) is third-down
placement: jumps centred the match
(`scroll_center_unless_visible_in`) where v1 places
it a third down below the bar.

v1 semantics, verified in source at the pin: if the
match slice is already in view (below the 56pt bar
clearance, above the composer) nothing scrolls;
otherwise it is placed with its 24pt slice top at
`56 + max(0, (viewport_h - 56) / 3 - 24)`, instant
(`scrollToItem`), re-placed from bounds up to three
times.

## Change

- `transcript::find_placement_center_y(viewport_h)`:
  v1's desired slice top + 12 (its midpoint), the
  form Rune's `Tx::scroll_key_center_at` takes for a
  keyed highlight (midpoint from the font-metric
  box, device-pixel snapped). Short viewports keep
  the slice just below the bar, as v1's `max(0, …)`.
- `scroll_to_active(tx, viewport_h)`: known viewport
  places third-down instantly (v1 placement is
  instant; the glide was the centre deviation's);
  unknown (no scroll report yet) keeps the old
  centre-unless-visible reveal.
- `Rest::transcript_viewport_h`: last viewport
  height from `on_scroll_offset_state`
  (`ScrollPos::viewport`), tracked open or closed;
  both reveal paths (step/select, settled-target
  poll) pass it through `jump_to_target`.
- Tests: placement formula (600pt viewport →
  225.333 midpoint; 100/56pt → 68, just below bar)
  in `jump_opens_fold_and_needs_older_page_like_v1`;
  viewport tracking asserted in
  `find_close_restores_reader_unless_scrolled`.
- Seeded find scene untouched (placement is a live
  scroll request, no paint change), so seeded parity
  is unchanged by construction; merge re-measure is
  the check. No paint gain claimed.

Named deviation kept: v1 scrolls nothing when the
match is already in view; Rune has no
unless-visible anchored placement and no synchronous
highlight bounds, so with a known viewport every
jump re-places to the third-down spot — stepping to
an already-visible match moves the transcript where
v1 holds still. That is the remaining placement
gap, replacing "centres instead of third-down".

## Left (named, not hidden)

- Already-in-view no-scroll (above), reading-row
  first jump, older-history paging, folded
  code-block expansion, reasoning/tool raw-text
  painting, local (not UTC) dates.
- Palette/sessions: split capped at two panes,
  sessions agent/project filter chips + provider
  marks + machine scope, `koko://` copy-link
  spelling unverified.
- Not release-ready: unsigned, no device test.
