# r73 find: dock SearchField shell + clear circle (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`kit/SearchField.tsx`, `kit/Field.tsx` (`FieldShell`),
and its dock callers (`dock/Diff.tsx` diff find/filter
+ branch-base search, `dock/CommitHistory.tsx` history
search, `dock/Explorer.tsx` file search,
`dock/LinkedItems.tsx` links search). This lane took
the r72 remains naming the diff find field: it sat in
the dock `search()` helper shared with the path
filter, so the helper got its own pass rather than a
find-only fork — every field it paints is a kit
SearchField in v1.

## Gaps fixed

- **No shell states on any dock search field.** v1's
  FieldShell paints the 1.5px accent edge over the
  `acc(0.07)` focus wash when focused and a 1px
  `field.hover` ink(0.10) edge on hover at rest.
  Rune's `search()` painted the resting fill in every
  state, so diff find, the path filter, history,
  explorer, links, and branch-base fields were
  indistinguishable focused but for the caret. The
  helper now paints through the shared `field_shell`
  (r71) and tracks focus by key in one
  `Dock::search_focused` flag (`note_search_focus`:
  a late blur from the previous field never unpaints
  the next).
- **No clear circle.** v1's SearchField shows a 16px
  clear circle (ink 0.12, hover 0.20, 9px x) once
  there is a value; Rune's dock fields had none (the
  editor/thread/output bars already did). It now
  paints in the helper and clears through the
  caller's own edit path, so branch-base still
  resets its page, and refocuses the input.
- **Accessible label was the placeholder.** History
  reads "Search history" (placeholder "Message,
  author, or hash") and explorer "Search files"
  (placeholder "Search files…") in v1; Rune labelled
  both with the placeholder. The helper takes the
  label separately now; other callers' labels already
  matched their placeholders.
- **Md right padding.** FieldShell paddingRight
  follows size (sm 8, md 10); Rune painted 8 on the
  md explorer field too. Now 10, the clear circle's
  right inset.

## Checked, already matching

- Resting fill, heights (sm 24 / md 28), radius,
  glyph, font, and placeholder ink unchanged, so
  seeded frames paint as before; seeded search
  fields are empty, so no clear circle enters a
  seeded frame, and focus/hover are live states no
  seeded frame holds.
- Diff find behavior untouched: count, announcer,
  visible-only matching, patch loading.

## Verification

- Unit test `search_focus_claims_and_releases_by_key`:
  claim, hand-off, late-blur, and release.
- Targeted check/test and clippy results are in the
  lane report; no CI green claim.
- No parity re-measure; the changed states are
  live-only (focus, hover, non-empty query) with no
  seeded frame.

## Remains

- The invalid field's 3px red halo
  (`field.invalidRing` rgba(224,46,42,0.18)
  outline) still has no Rune outline primitive in
  the pinned rev; owed, not approximated.
- Other kit fields outside the find/search bars
  (secret forms, dialogs, settings) still lack shell
  states; `field_shell` is there for that kit-wide
  pass, other lanes' files.
- Explorer search text mode (v1 placeholder/label
  switch to "Search text…") still absent; explorer
  lane's surface.
- Replace toggle `expanded` state: pinned Rune
  exposes `a11y_selected` but no expanded
  equivalent yet.
- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Not release-ready: unsigned, Grope device test
  pending.
