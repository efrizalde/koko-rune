# Settings r77 — Accent-folded settings search

Lane `feat/r77-settings`, base `21914ef`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r76.md`: the MCP section
(needs the daemon-lane `providers.list` catalog
decode), tabular digits / FieldShell
click-to-focus, arrow-key row focus, accent
folding, and friends. This lane closes accent
folding: the port lowercased only, so a typed
accent (`quiét`, `délégation`) missed the ASCII
index copy entirely.

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/sections.ts` at
  `4dcaca7`: `searchSettings` matches through
  `foldSearchText` / `matchSearchText` /
  `prepareSearchQuery` from
  `packages/koko-client/src/searchText.ts`;
  heading tiers compare the folded heading to the
  folded phrase, exact tab label likewise.
- v1 `searchText.ts`: folding lowercases,
  decomposes (NFKD), and strips nonspacing /
  enclosing marks only for Latin, Greek, and
  Cyrillic graphemes (`isStrippedScript` ranges,
  fullwidth letters included); Indic, Thai, and
  other scripts keep their vowel signs and marks.
  Letters that do not decompose expand (`ß`→`ss`,
  `æ`→`ae`, `œ`→`oe`, `ø`→`o`, `đ`/`ð`→`d`,
  `þ`→`th`, `ł`→`l`, `ħ`→`h`, `ŋ`→`n`, `ı`→`i`,
  final sigma `ς`→`σ`).
- The port's `search_results` / `search_entries`
  / `visible_tabs` lowercased both sides and
  named the gap in the `search_results` doc.

## Ported

- `fold_search_text` + `is_stripped_script` in
  `src/settings.rs`, mirroring the v1 ranges,
  mark stripping (via `rune_unicode::lookup`
  general category, already a direct dependency
  for the find matcher), and expansions, plus
  fullwidth letters to ASCII and `ª`/`º` to
  `a`/`o` (v1 reaches those through NFKD). A
  decomposed accent (`e` + combining acute)
  strips with its base letter, as v1's grapheme
  fold does.
- `search_results` folds the query phrase, every
  candidate heading/keyword/description, and the
  exact-tab comparison; `search_entries`,
  `visible_tabs`, and the sidebar deep-link query
  fold likewise, so the ranked rows and the tab
  filter agree.
- Test `search_folds_accents_like_v1` pins
  precomposed/decomposed equivalence, expansions,
  Greek final sigma, Cyrillic `ё`, fullwidth,
  marks kept outside the stripped scripts, and an
  accented query landing on the same rows.

## Left (named, not hidden)

- NFKD compatibility forms beyond the named
  expansions (digraphs like `ĳ`, long `ſ`) stay
  unfolded: `rune_unicode` decomposes canonically
  only, and no second Unicode stack was added for
  this lane.
- The `Tools the Coordinator may use` MCP
  section, as r76 left it: needs the daemon-lane
  `providers.list` catalog decode
  (`coordinator_mcp_servers`) first.
- Tabular digits are not forced; a click on the
  Delegation field's padding/unit does not focus
  the input (v1 FieldShell `onClick`).
- Arrow-key row focus, landed-row anchor,
  cycle-on-press selects (schedule editor,
  pairing expiry) — as r76 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on `src/settings.rs`; CI is the
  full gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
