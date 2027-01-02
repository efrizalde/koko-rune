# r94 settings-storage: landing scrolls to top, no focus ring

Gap (r93 measure vs `reference-4dcaca7`:
settings-storage 91.16 light / 77.77 dark): not a
dark-token divergence. Visually, the seeded snap
paints the Storage tab top (title, Database card)
with the Worktrees header mid-pane at y~505 and
blue focus rules across its row, where the v1 ref
lands via search with Worktrees at the top of the
pane and no ring. Light scores higher only because
its flat surfaces match within Δ8 despite the
~450px framing shift; dark card/background
contrast punishes the same shift.

Cause: `tick_landing` revealed the aimed header
with `scroll_into_view_in` — a minimal reveal, so
a header already on screen never moves — and
focused it with `ring=true`. v1 at `4dcaca7`:
`settings/anchor.ts` `revealHeader` scrolls the
header to the top (`controls.tsx` Section: "it
lands at the top of the page"), retrying ≤30
frames; focus goes to the `tabIndex={-1}` header
via `focusElement`, painting no ring in the ref.

Port (`src/settings.rs` `tick_landing` only):
`tx.scroll_key_to(key, 0.0)` (header top flush
with the pane top, placed from the commit's
layout) on each retry poll, and `tx.focus(key,
false)`. Applies to every search/deep-link
landing, not just Storage. Test
`landing_anchor_aims_at_holding_section` extended:
30 polls drain the tries, header focus fires
once at poll 5.

Left: control-row landing still falls back to
the section (r82); re-measure owed at land time —
expect both themes to jump once framing matches,
remaining delta is text AA / row pitch. Not
release-ready: unsigned, no device test.
