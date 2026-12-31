# r67 requests: 44e1640..4dcaca7 card flattening

Delta read as text via `gh api compare` (12 files):
Card, CollapsedBar, AccountCards, Activity, ComposerTray,
PlanStrip, Question, ScheduleCard, TypingHint, VisualAnswer,
keys.verify, transcript/Requests. It is a visual flattening
pass, no model/copy change: radius 12 panel, `borderLight`
hairlines, bare glyphs, plain chips, hide chevron in the
title row.

r66 verified on this base (62cc69b): connector, notes/tasks
and ExitPlanMode cards + 750ms answer floor already landed
(a519c61); not redone.

Ported (`requests_view` in src/settings.rs, tray header in
src/main.rs):

- StackedPanel: radius 13 -> 12, border `wash(0.076)` ->
  `border_light()` on card, restore notice and queue
  slivers.
- Hide: the standalone "Hide while I read" text row above
  the card is gone; a 24px chevron-down button
  (`request-hide`, label "Hide while I read") sits at the
  end of the title row (v1 `ApprovalHide` +
  `HideRequestControl`). Folding still answers nothing
  (existing stack test asserts `answered` stays empty).
- CardShell pad 15/13 -> 12/10; header tile loses its fill,
  glyph 14 -> 16 in text-secondary ink; queue badge
  px 7/radius 10 -> px 6/radius 6; context chip loses pill
  fill/padding, height 22 -> 20, glyph 12; meta 12.5 -> 12,
  margin-top 6 -> 4.
- Well: radius 9 -> 8, pad 11/10 -> 8/8, fill -> code
  surface token, rim -> `border_light()`.
- Option rows radius 10 -> 8; inline code tag height
  20 -> 18, px 5 -> 6.
- Hints: margin-top 8 + padding-top 8 under a
  `borderLight` top hairline (was margin-top 6, no rule).
- Collapsed bar: now inside the radius-12 popover panel
  (was a bare row), margin 4, px 10, radius 8, label
  13/text ink, "Show" 12 in accent ink.
- ComposerTray header: 36 row with `borderLight` bottom
  hairline while open; toggle is a 28 hover row inset 4,
  radius 8, summary 13 in full text ink (was 12 dim).

Not ported, named plainly:

- AccountCards (title 13/600, focusable reason), Activity
  (pad 10, held-row align), PlanStrip (radius 8, text
  inks, list top hairline), ScheduleCard (name 14/600,
  shared hide control), TypingHint/HeldHint (bar geometry
  as collapsed bar), VisualAnswer (border instead of
  accent tint, bare 16 glyph), Question preview well
  radius 8: no Rune surface paints these yet (no
  `held-message`/`visual-answer`/`account-card`/
  `typing-hint`/`schedule-review` keys in src/; the plan
  checklist strip in transcript.rs is the transcript
  lane's file and its geometry already differs from v1
  PlanStrip beyond this delta). Their delta values above
  are the spec when those surfaces land.
- keys.verify: hide-by-Enter is covered by the role-button
  hide control + existing fold test; the expand shortcut
  (cmd-e mac / ctrl-e elsewhere) has no Rune equivalent —
  the well never clamps, so there is nothing to expand.
  Clamped well + expand link remain owed with the
  question-card depth.
- StatusRow flattening (top hairline, no fill): no
  StatusRow equivalent paints in Rune requests yet.

Seeded requests scene will shift with the new geometry;
no parity % claimed until refs re-capture at 4dcaca7.
Not release-ready: unsigned, no device test.
