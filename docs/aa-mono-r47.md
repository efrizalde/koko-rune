# Round 47 AA mono/dock (vs 7d6028d refs)

Lane `feat/aa-mono-r47`, base origin/main `1b48e1e`,
koko pin/refs `7d6028d`. Δ8/255 whole-frame 1280x820
plus region counts, seeded CI snaps: base run
52036366103 (`0f28fc3`), lane runs 52038788480 /
52039383202 / 52039998719.

## Audit (v1 7d6028d read as text)

- Code/editor mono is Geist Mono: `platform/fonts.ts`
  `FONTS.mono = 'Geist Mono'`, advance 0.6em,
  GeistMono-Variable registered; `dock/FileEditor.tsx`
  12px/20 line-height, colour `t.text`, theme
  `cachedMarkdownTheme` -> `githubSyntax` BASE_KINDS
  (GitHub/Primer slots: dark keyword #ff7b72, entity
  #ffa657, constant #79c0ff, fn #d2a8ff, string
  #a5d6ff, comment #8b949e; light #cf222e/#953800/
  #0550ae/#8250df/#0a3069/#6e7781). Ours matches:
  GeistMono-Regular embedded (advance 600/1000),
  editor 12/20, dark slots exact, light slots stepped
  darker at alpha 0.95 (r19/r36 measured), plain ink
  dim(0.94) dark / alpha 0.985 light. Word-core audit
  on the seeded webhook.rs (types, properties,
  parameters, methods, operators) matches the ref
  classification everywhere sampled; ink-scale sim on
  the code region (x786+, y100+) optima at k=1.0 both
  themes (dark bad 14961, light 10172), shift sim best
  at (0,0). Editor is at the AA floor; 0px changed by
  this lane (editor 95.0541/94.3086 whole, dock region
  97.5480/96.4295, code 97.1401/95.7937, before=after).
  Eye-checked editor-dark crop vs ref: geometry,
  classification and hues on ref, residual stem
  solidity/fringe.
- Terminal mono is NOT Geist: `terminal/Terminal.tsx`
  FONT='JetBrains Mono', weight 300 (bold 500, italics
  own family), size 12*7/7.2=11.667, cell 7x21.5,
  faces registered in main.tsx FONTS. Ours painted
  Geist Mono Regular at 300/500 (only mono face
  embedded) — the owed-since-r12 family registration.
- Transcript code fences (`transcript.rs highlight`)
  ignore theme (`let _ = t`, light hues in dark) but
  no seeded frame shows a fence, so unmeasured here;
  left owed rather than changed blind.

## Change

Embed v1's five JetBrains Mono faces (Light, Medium,
LightItalic, MediumItalic, Regular; OFL, advance
600/1000em so the 7px cell is unchanged), register in
AppSpec fonts, point both terminal screens (dock pane
+ account sign-in) at `Family::Named("JetBrains
Mono")` via `term_font()`. Baseline mt(1): JetBrains
ascent sits ink 1px high in the 21px row (first-row
ink y112 vs ref y113). Ink at v1 full opacity (the
0.90/0.97 alphas compensated Geist stems).

## Measure (terminal, base -> lane)

Terminal whole-frame: light 95.4891 -> 95.8738
(+0.3847, bad 47346 -> 43309), dark 95.1895 ->
95.4865 (+0.2970, bad 50491 -> 47374). Pane region
(x726+): light 98.2698 -> 99.1584 (bad 7860 -> 3823),
dark 98.1060 -> 98.7922 (bad 8604 -> 5487). Rows
region: light bad 7337 -> 3300, dark 7988 -> 4871.
Probes on the way: family alone (alpha kept, no
baseline step) measured negative (pane bad +1535/
+1486 — ink 1px high), mt(-1) sign error cost ~1k
more; both reverted by the mt(1) + full-opacity
final. Every other seeded frame byte-identical to
base except pal-detail clock digits (wall-clock
seed). Eye-checked terminal-dark and editor-dark
crops vs refs: terminal now v1-like JetBrains
glyphs on the ref baseline; editor unchanged.

Gate: CI linux green (fmt + clippy -D warnings + test
+ snaps) on lane runs; windows in progress at measure.
Not release-ready: unsigned, no device test.
