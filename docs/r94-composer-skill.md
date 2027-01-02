# Composer skill-insert r94: list anchor

Judge: koko `4dcaca7` (v0.5.8), frame
`parity/v052/reference-4dcaca7/composer-skill-insert-{light,dark}-1280x820.png`
(r93: 81.78 light / 81.69 dark).

## Diagnosis

Measured on the ref frame: the completion list
spans x422-1157, y484-741 (border rows y484 and
y741), first row fill y520-555, attached Review
row y592-627, and the composer top is y749 — the
list floats 8px above the composer, as v1
`CompletionList` anchors to the composer box.

Rune's `skill_menu_el` anchored the list's bottom
edge at y700 in every thread state, 41px too
high: the whole list painted over the transcript
with a dead gap above the composer. That offset
is the frame's largest divergence; row height,
sections, fills, hint and attached check already
match the ref geometry once the list lands.

## Port

- `src/main.rs` `skill_menu_el`: thread-state
  bottom anchor 700 -> 741 (narrow, empty
  transcript, and populated thread; the composer
  top is y749 in all three). New-chat anchor
  unchanged (no ref frame carries it).
- Seeded-scene test now asserts the list center
  (y613) and first-row center (y538) against the
  ref geometry.

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- `pal_menu_el` carries the same y700 thread
  anchor tuple; left for the pals lane.
- New-chat skill list anchor (y430, x394 w792)
  has no v1 ref frame; unverified.
- Tray sections beyond queued, `@pastedN` chip:
  unchanged from r93.
