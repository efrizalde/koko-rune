# r89 theme lane

Judge: koko v1 `4dcaca7` (refs `reference-4dcaca7`,
`docs/parity-r81.md`). Audited against v1 source at that pin
(read-only `gh api repos/efrizalde/koko`):

- `theme.seed.generated.ts` seeds + signature themes in
  `theme/catalog.ts`: all 47 built-ins match (id, name,
  variant, category, six seed colors).
- `theme/syntax.ts` `CURATED_SYNTAX` + `deriveTerminalPalette`:
  curated slots and ANSI derivation match
  `src/syntax_palette.rs`. (v1 also returns a terminal
  `selection` rgba(accent, 0.25 dark / 0.20 light); the port's
  `TermPalette` has no selection field and no caller paints
  one yet — left for the lane that wires terminal selection.)
- `packages/koko-client/src/fileIcons.ts`: brand mark colors,
  generic colors, and basename/prefix/extension/MIME tables
  all match `src/file_icons.rs`.
- Own-bubble presets/converge, palette extraction, and the
  Zed/base16/Ghostty import seed mappings match.

## Gap fixed

VS Code theme import accent fallback. v1
`apps/gpuix/src/theme/importExport.ts` `parseVsCodeTheme`
(at `4dcaca7`):

```ts
(relativeLuminance(surface) > 0.45 ? '#0169cc' : '#d8f795')
```

The port keyed the fallback off the declared variant
(`type: "dark"` → lime `#d8f795`, light → blue `#0169cc`).
When the declared type contradicts the editor background —
a dark-typed theme on a pale surface, or light on a dark
one — the imported accent (and the skill color, which falls
back to accent) painted the wrong token. `import_vscode`
now uses `luminance(surface) > 0.45` exactly as v1; the
diff-added/removed fallbacks stay variant-keyed, as in v1.

Test: `foreign_importers` gains both contradicting cases.
