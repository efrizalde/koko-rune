# r92 requests: wells paint glass like v1

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/requests/Card.tsx` `useCardTokens` /
`Well`, `Question.tsx` `PreviewWell`, `theme.ts`
`glassTokens`, `background/model.ts`
`effectiveWindowState`). Next gap after r90, from its
owed list: the glass-material well fill. Every request
well here painted the solid `codeSurface` wash inside
`borderLight` in every material; v1 swaps both paints
on whole-window glass.

Port (`src/settings.rs` requests only):

- `request_well_paint` is v1 `wellFill` / `wellRim`:
  glass paints `rgba(0,0,0,0.16)` inside the frost rim
  (white 10% dark, ink `rgb(13,13,13)` 10% light);
  solid and sidebar-only keep the wash (ink 4% light /
  2.6% dark) inside `borderLight`, byte-identical to
  before, so seeded scenes do not move and no parity
  % is claimed.
- Glass is v1 scope `window` (`effectiveWindowState`):
  a window-scope backdrop forces it over a solid
  material, a sidebar-scope backdrop forces it off
  over window material, a draft backdrop and no
  backdrop leave the variant material to decide
  (translucent past sidebar-only, per variant).
- All three well sites take the one paint: the content
  well, the cursor row's preview well (inline and
  pane), and the empty preview pane — v1 `Well` and
  `PreviewWell` share the tokens.

Honest limit: the card around the well still paints
solid popover in every material; v1's stacked panel
takes the `frostStacked` glass fill there, and the
frosted quiet-ink lift rides with it. That half is
still owed with the panel paint. Reduce-transparency /
increase-contrast forcing scope none has no pref in
this port yet, so it cannot gate the well either.

Test: `request_well_paints_glass_like_v1` walks solid,
sidebar-only, whole-window per variant, and the
window/sidebar backdrop overrides, both variants.

Still owed, named plainly (carried from r90):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards, the question card's
fuller v1 shape (multi-question steps/review,
"Add a note…" beside a picked option with
select-then-Send, attachments in the payload),
Markdown rendering + syntax highlighting inside the
preview well and the question body, and the card's
own frostStacked glass fill + quiet-ink lift.
Not release-ready: unsigned, no device test.
