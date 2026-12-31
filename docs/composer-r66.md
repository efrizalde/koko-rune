# Composer r66: single-row started chat

Port of the v1 fa16153 delta (#2322, `composer/singleRow.ts`,
audited in `docs/refs-fa16153.md`, still current at pin
44e1640 v0.5.7): in a started chat, while the draft fits
one visual line, the footer row (interaction/goal/stash
strip + permission/model tab) stands down and the editor
card is the whole composer. Growing past one line (wrap
or newline) brings the footer back; shortening hides it
again. The editor never remounts, so caret/selection
survive. Attached shape's square bottom-right corner
rounds while single-row (no hanging tab).

Gate ported 1:1 from `composerSingleRow`: started,
not chat-only (Pal), not legacy, lines <= 1, no newline,
no attachments, no quote chips, no send error, no queued
edit, stash list closed, no caught secret, no elevated
mode (auto/full-access permission or non-default
interaction), footer not pinned. A footer menu opened
from outside (keyboard model picker, permission,
interaction) pins the footer; closing settles back.

Named Rune deltas (honest gaps):

- Visual lines are estimated from draft width per
  character class (editor inner ~650px, ~216 narrow);
  v1 measures laid-out editor height. Near the wrap
  boundary the row can flip a character early/late.
- No IME-composition hold: v1 holds the row state while
  composing; Rune exposes no composing state here.
- No launch morph and no paste-notice/feedback line
  state in Rune, so `launch`/`notices` have no input;
  `message` is the send error only.
- v1's FooterActivity queue/task toggle rides in the
  single row; Rune's queued tray already sits above the
  composer and stays visible, so queued follow-ups stay
  reachable, but there is no in-row toggle.

Tests: `composer_single_row_matches_v1_gate` (v1
`singleRow.test.ts` cases + line estimate) and
`composer_single_row_stands_footer_down` (footer absent
single-row, returns on newline/new-chat/full-access/
open picker). Parity vs reference-44e1640 not measured
in this lane; transcript frames should move toward the
fa16153+ refs, which paint the single row.
