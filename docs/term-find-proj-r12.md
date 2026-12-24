# Round 12 terminal/find/projects parity

Lane `feat/term-find-proj-r12`, base main `0a4badf`,
v1 judge `49fe014` (0.4.3, re-verified latest koko
main at lane start). Structural ink/border/shadow
calibration only (`src/rest.rs`, `src/projects/overlay.rs`);
dock and sweep files untouched. Seeded snaps measured
locally (CPU painter) with `xtask compare` Δ8 whole-frame
1280x820 vs `parity/r5/reference-49fe014/`; local baseline
terminal 94.75/94.54 (committed CI snaps 94.70/94.50),
find 94.80/94.60, projects 94.85/94.70 (both exact).

Geometry was already at the optimum: ±1/±2px shift tests
lose on all three surfaces both themes, panel/menu bg
extents match the refs exactly (find x816-1253,
projects x277-562 y200-319), terminal line tops/x-extents
match (pitch 21, ink x759). Remaining mismatch is text
AA fringe (v1 LCD spread vs hinted cores, docs/text-aa.md
ceiling) plus shared sidebar/transcript/composer chrome
in the same frames, which is not these surfaces' code.

Changes, each recorded from v1 source at 49fe014 or
measured ink cores in the refs:

- Projects menus (`menu_panel`, add/view/filter): v1
  `composer/Menu.tsx` popoverStyle — radius 12 -> 10.4
  (0.65rem), border wash(0.10) -> wash(0.07) (t.border;
  ref border #e2e1dc/#3c3c3c, was #dbdad6/#434343),
  shadow -> surfaceShadow (light y4 blur18 alpha .07,
  dark y6 blur24 alpha .24; v1 spread -6/-10 has no
  Rune equivalent, alpha carries it). Below-menu shadow
  rows now sit on the ref gradient.
- Terminal screen base ink: neutral dim -> v1
  `terminal/palette.ts` foreground tint at the same
  strength (light rgb(28,33,41) alpha .67, dark
  rgb(237,241,247) alpha .70). Alpha sweeps ±.05 both
  themes were flat/worse, so strength is unchanged;
  v1's JetBrains Mono 300 at 11.67px (cell 7x21.5) vs
  our Geist Mono 12 is the residual glyph difference —
  registering a second mono family is a main.rs change,
  left for the sweep lane.
- Terminal header: trailing +/panel icons dim .75 -> .52
  (ref core ~129 light / ~137 dark, ours was 70/194);
  close-session x dim .62 -> .38 (ref core is
  tertiary-faint both themes); header glyph dark
  dim .78 -> .87 (ref core 209 vs ours 187; light kept).
- Find bar: dark tertiary labels (From/To/Showing/when)
  dim .34 -> .29 (ref core ~103-112 vs ours 115-120;
  light .34 kept — .29 measured worse light); panel
  shadow light blur 8/alpha .12 -> blur 14/alpha .07
  (v1 y2 blur8 spread-2 alpha .12; no-spread Rune shadow
  concentrated into two dark rows under the panel).

Δ8 whole-frame light/dark, local before -> after:
terminal 94.75/94.54 -> 94.76/94.55, find
94.80/94.60 -> 94.80/94.61, projects
94.85/94.70 -> 94.86/94.71. Small and stated plainly:
these surfaces are at the text-AA ceiling structurally;
the gains are eye-closer ink/border/shadow, not layout.
Eye-checked 2x crops vs refs light: v1-like, no
clipping; terminal light text still thinner/cooler
than ref (fringe), find/projects near-identical.

Owed remainder (not trivial, not taken): terminal
JetBrains Mono family registration (main.rs), blink/
overline paint, paste-from-menu, visibility/activity
votes, agent-CLI menu, per-tab close, pane resize;
find archived-hit jump call-site, reading-row tracking,
⇧Enter, local-midnight date bounds, focus/select-all
on ⌘F; projects space editor/delete/reorder. No
release-ready claim: unsigned, Grope device test zero.
