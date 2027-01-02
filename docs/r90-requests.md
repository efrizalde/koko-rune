# r90 requests: the collapsed bar is a keyboard button

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/CollapsedBar.tsx`,
`collapse.ts`, `Card.tsx` `HideRequestControl`).
Next gap after r89's collapse-by-id: the fold worked,
but only by pointer. The bar painted `role="button"`
with a press handler and nothing else — not focusable,
no Tab stop, and `request_key` stands down while
collapsed — so a keyboard reader who hid a card could
not reopen it. The hide chevron had the same hole.

v1: `CollapsedRequestBar` is `tabIndex={0}` +
`autoFocus`, Enter or Space expands, focus-visible
outline; `HideRequestControl` is an `IconButton`.

Port (requests rows in `src/settings.rs`, test in
`src/main.rs`):

- The collapsed bar is focusable, always a Tab stop,
  and `press_on_return`, matching the settings nav /
  select-trigger precedent for v1 `tabIndex={0}` +
  Enter/Space rows.
- The hide chevron is the same kind of Tab stop, and
  its press focuses the bar as it shows
  (`focus_when_shown`), the bar's v1 `autoFocus` on
  the hide transition — focus lands on Show, never
  nowhere.
- Seeded scene unchanged (seeded cards paint open),
  so no parity % is claimed.

Honest limit: returning to a thread whose card is
already folded (r89) does not steal focus for the
bar; v1's bare `autoFocus` would, but taking the
composer's focus on a thread switch is worse than
the Tab stop that now reaches it. The typing-guard
hint (`TypingHint`) has the same keyboard shape in
v1 and is still owed with that surface.

Test: `requests_stack_over_transcript_and_hide_folds_to_bar`
now also expands by Return and by Space after hiding,
before the pointer leg.

Still owed, named plainly (carried from r88):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards, the question card's
fuller v1 shape (multi-question steps/review,
"Add a note…" beside a picked option with
select-then-Send, attachments in the payload),
Markdown rendering + syntax highlighting inside the
preview well and the question body, and the
glass-material well fill.
Not release-ready: unsigned, no device test.
