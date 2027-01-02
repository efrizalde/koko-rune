# r93 requests: the stacked panel paints frostStacked like v1

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`apps/gpuix/src/transcript/Requests.tsx`
`StackedPanel` / `QueueSlivers`, `theme.ts`
`glassTokens`, `platform/translucency.ts`
`glassRecipe` / `SURFACE_DEFAULT`, `platform/glass.ts`
`frostFill`). Next gap after r92, from its owed list:
the card around the well still painted solid popover
in every material; v1's stacked panel takes the
`frostStacked` glass fill there.

Port (`src/settings.rs` requests only):

- `request_panel_paint` is v1's panel fill + rim:
  whole-window glass paints the `frostStacked`
  recipe (dark `rgb(46,46,46)` 48%, light white 60%,
  each scaled by the Surface opacity over its 55/70
  default, capped at 1) inside the frost rim (white
  10% dark, ink `rgb(13,13,13)` 10% light); solid
  and sidebar-only keep the opaque popover inside
  `borderLight`, byte-identical to before, so seeded
  scenes do not move and no parity % is claimed.
- Glass is the same scope-`window` rule the r92
  well uses, now shared as `request_glass` (window
  backdrop forces it, sidebar backdrop forces it
  off, else the variant material decides).
- Every panel site takes the one paint: the front
  card, the queue slivers (element opacity
  multiplies fill and rim on glass, as v1's element
  opacity does), the collapsed bar's panel, and the
  expired-answer restore notice — all four sit in
  v1's one `StackedPanel`.

Honest limits: Rune has no backdrop-blur substrate,
so the alpha tint paints over what is under it
instead of blurring it (the composer fill's
precedent; v1 `frostFill` would take `denseFloat`
where its blur cannot run). The `GlassEdge`
highlight and the frosted quiet-ink lift
(`frostQuietTheme`: secondary/tertiary lifted on
the frost) still ride with the panel and are still
owed. A custom theme's tinted frost rgb is not
derived here; the recipe rgb is the default
theme's, as in the composer fill. Reduce-
transparency / increase-contrast forcing scope none
has no pref in this port yet, so it cannot gate
the panel either.

Test: `request_panel_paints_frost_stacked_like_v1`
walks solid, sidebar-only, whole-window per
variant, Surface-opacity scaling and its cap,
sliver opacity, and the window/sidebar backdrop
overrides.

Still owed, named plainly (carried from r92):
StatusRow surfaces, AccountCards / Activity /
PlanStrip / ScheduleCard / TypingHint (typing guard)
/ VisualAnswer surfaces, decline note for summoned
sign-in/permission/SSH cards, the question card's
fuller v1 shape (multi-question steps/review,
"Add a note…" beside a picked option with
select-then-Send, attachments in the payload),
Markdown rendering + syntax highlighting inside the
preview well and the question body, and the panel's
GlassEdge highlight + frosted quiet-ink lift.
Not release-ready: unsigned, no device test.
