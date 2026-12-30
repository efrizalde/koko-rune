# r64 requests: computer-use consent card

Audit (2026-12-30, off origin/main 7f67289; requests
86.18 vs reference-fa16153, r63 stack/hide merged):
latest koko main is `5172639` (v0.5.6, 202 ahead of
fa16153). Requests delta fa16153..5172639 is small —
clipboard consent card (#2362), pick size near-MB
rounding, plan-strip "All 1 task done" singular — but
checking the card model against v1 `requests/model.ts`
at 5172639 showed the whole `koko_computer_use` consent
card was missing in Rune: it fell through to the generic
"Allow koko_computer_use?" well with Allow once/Decline,
so background/foreground/clipboard asks all painted
wrong and the always-in-background scope was
unanswerable.

Ported 1:1 (`request_from_approval`, v1
`userInput.ts computerConsent` + `model.ts` computer
card, copy exact):

- Background: "Let this chat use {app}?", meta "It works
  in the background…", rows Allow for this turn
  (`allow_once`) / Allow for this session
  (`allow_always`) / Always allow {app} in the
  background (`submit {scope:"always"}`, existing
  `submit_always` arm) / Decline.
- Foreground: "Let this chat take over your cursor in
  {app}?", front-and-avoid-typing meta, no always row.
- Clipboard (new in 5172639): "Let this chat paste from
  your clipboard into {app}?", meta "The clipboard
  content is not shown here. This asks every time.",
  rows Allow this paste / Decline only — one paste,
  asked every time, content never on the card.
- Chip reads "Computer use" (v1 chip label, not the
  folder), header glyph is the laptop mark, no content
  well (consent card, like browser). Missing app reads
  "this app".

Seeded requests scene unchanged (no computer card in
the seed), so no parity % claimed; the 86.18 vs
fa16153 is the seeded frame (composer single-row delta
+ stack geometry), not this card. Owed: connector /
notes-tasks / ExitPlanMode cards still generic,
750ms answer floor for computer/browser consent,
pick-size near-MB + plan-strip singular (no Rune
surface paints those strings yet), seeded computer
scene + ref frame. Not release-ready: unsigned, no
device test.
