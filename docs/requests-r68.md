# r68 requests: well clamp, option geometry, folder chip

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/Card.tsx`, `ApprovalCard.tsx`, `CollapsedBar.tsx`,
`collapse.ts`, `choices.tsx`) plus the seeded frame
`parity/r4/reference-4dcaca7/requests-light-1280x820.png`
(extracted from git; sparse checkout excludes `parity/`).
Ref measured: highlight fill y597..629 (32 tall), option
label pitch 35, folder glyph is a gray outline, code chip
in row 2. r67's flattening verified present, not redone.

Fixed (`requests_view` + `request_from_approval` in
`src/settings.rs` only):

- Clamped well + ExpandLink (owed since r67): command and
  plan wells clamp at 6 lines, plain text at 8 (v1
  CodeWell/TextWell/PlanWell); expanded plan caps at 60.
  Link row is v1 geometry: 22 tall, mt 4, 12 chevron
  (right collapsed / down expanded), 12/500 label
  ("Show all N lines" / "Show full plan" / "Show less"),
  "or press" tertiary, key chips. Expanded state is keyed
  by front request id (`request_well_expanded_for`), so a
  new front card starts clamped. Notes/tasks previews are
  not line-clamped (v1 NotesWell has its own checklist
  clamp, still owed). Clamp counts source lines; v1 also
  splits command operators into rows (`shell.ts`), not
  ported here.
- Option rows: every row min-height 32 with list gap 2
  (v1 OptionRow/OptionList), was highlighted 32 / plain
  36 / no gap — card was 4px too tall on a 3-row card.
  Inline code chip back to v1 RowLabel h20/px5 (r67's
  18/6 was not RowLabel). Dark alphas: queue badge
  0.16 -> 0.20, highlight 0.16 -> 0.17 (v1 tokens).
- Folder chip: label now v1 `folderLabel` (home-relative,
  tail-only past 30 chars with ellipsis) instead of the
  raw cwd; glyph is tertiary ink, not yellow, and paints
  only on the folder chip — named-surface chips (connector
  server, "Computer use", "Plan mode") paint bare, and an
  empty chip paints nothing (v1 chip undefined).

Tests: `folder_label_and_well_clamp_match_v1` covers the
label and clamp rules. Local: `cargo fmt` on the touched
file; full test/clippy left to CI (12 lanes, 1.5 CPU).

Still owed, named plainly: cmd/ctrl-E expand shortcut
(link click works; no window key handler wired for it),
arrow-key highlight movement and digit/Enter answering
(hint paints, rows are click-only; highlight is always
row 1), decline-note field, shell token colouring in the
command well, NotesWell checklist clamp, StatusRow /
sending / cancelling states, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint / VisualAnswer
surfaces (r67 list). Seeded requests scene shifts ~4px
shorter; no parity % claimed. Not release-ready:
unsigned, no device test.
