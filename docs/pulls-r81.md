# Pulls r81: timeline author avatar disc

Base `2b9ea82`, judge koko `4dcaca7` v0.5.8 (= pin,
latest main re-checked). Evidence read at the pin via
`gh api`: `apps/gpuix/src/pulls/timeline/Timeline.tsx`
(`TimelineRow`), `apps/gpuix/src/kit/Avatar.tsx`
(`Avatar`, `avatarHue`), `packages/koko-client/src/
text.ts` (`firstGrapheme`). Prior slice:
docs/pulls-r80.md; its owed list named avatars.

## Audit

Every v1 timeline row leads with the author's 16px
`Avatar` beside the name: GitHub's picture when it
loads, else the first letter of the login in white
600 at half size on `oklch(0.62 0.12 hue)`, the hue
hashed from the login (`h = h*31 + unit mod 360`).
Rune painted no avatar at all, and `avatar_url` is
dropped at parse, so rows read as bare text.

## Landed

- `src/dock.rs`: `timeline_headline` takes the raw
  login and leads with the 16px disc (radius 8, white
  8px/600 letter), reusing the existing `pal_hue` /
  `oklch_disc` ports of the same v1 formulas; the
  opened, push, and event rows pass their author.
  `avatar_letter` ports the letter arm (first grapheme
  uppercased; empty login letterless, hue 0, while the
  headline still reads "Someone" as in v1). Test
  extended in `timeline_body_clamp_and_cap_host_
  follow_v1` (letters, empty login, hue values).

Named deviation: the picture arm is not ported; it
needs v1's fetch-into-image-cache substrate and
`avatar_url` parsing, so the letter arm paints always,
which is v1's own until-arrives / fetch-failed state.
First char stands in for first grapheme (logins are
plain usernames).

## Verification

`rustfmt --edition 2024` applied to `src/dock.rs`.
Targeted check after the first push; results in the
lane report. Branch CI gates clippy/test. Parity vs
`4dcaca7` refs not measured in this lane (the seeded
detail paints no live timeline rows; the disc paints
only on fetched events).

## Owed still

- Verdict card / merge-review-close actions, diff/files
  tab, rename (docs/pulls-r68.md list).
- Reports deviations and Guide tab (r67/r68 notes);
  Actions/Issues negative-cache wiring; inline
  Send-to-agent checkbox, avatar picture arm, Address
  feedback and the comment box (Timeline.tsx, same
  audit); check Fix-with-agent / open-in-Koko /
  Actions link (r74); viewState section/scroll restore
  with the surfaces that paint them.

Not release-ready: unsigned, no device test.
