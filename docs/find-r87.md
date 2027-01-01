# r87 find: editor regex property names speak JS (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/dock/fileFind.ts` (`findMatches` builds
`new RegExp(bounded, "gu" + (caseSensitive ? "" : "i"))`,
`Bad pattern` on throw). The r86 remains named this
exact slice — property-escape names inside `\p{…}`
following Rust's table, not JS's — so this lane closed
it. (r86's example was wrong, checked here: `\p{gc=L}`
is JS-valid and still matches.) JS semantics
cross-checked against Node's RegExp `gu` (not v1 code;
nothing JS added to the repo), Rust's against the
pinned `regex` 1.13.2.

## Gap fixed

- **Rust-only property names matched.** `\p{Greek}` /
  `\p{Latin}` / `\p{Common}` (a script alone),
  `\p{IsAlphabetic}`, `\p{Age=3.0}` / `\p{Age:3.0}`, and
  Rust's loose spelling (`\p{ascii}`, `\p{LETTER}`,
  `\p{Letter }`, `\p{gc = L}`, `\p{gc=letter}`,
  `\p{sc=greek}`, `\p{sc=GREEK}`,
  `\p{General-Category=Letter}`) all matched here; JS
  `u` mode throws on every one. Now `js_property` in
  `src/file_find.rs` admits only JS's names: a lone
  general-category value (incl. the `cntrl`/`digit`/
  `punct`/`Combining_Mark` aliases) or binary property
  (long name or alias), or `gc`/`General_Category` with
  a category value, or `sc`/`Script`/`scx`/
  `Script_Extensions` with an exactly-spelled script
  value (`Latn`, `Old_Italic`, `SignWriting`). The
  rest report `Bad pattern`, as v1 does. A range
  touching `\p{…}` in a class is likewise a JS error
  and now reports `Bad pattern` instead of relying on
  the Rust compiler to reject the rewritten form.
- **JS names Rust lacks were `Bad pattern`.**
  `\p{Cs}` / `\p{Surrogate}` (also `gc=`) and
  `\p{sc=Unknown}` / `\p{scx=Zzzz}` match in v1 and
  failed to compile here. Both rewrite exactly: `Cs`
  to the empty class (its negation to any-char), and
  script `Unknown` to the unassigned-plus-private-use
  union `\p{Cn}`/`\p{Co}`, in and out of a class,
  negated or not.

## Checked, already matching

- `\p{L}`, `\p{Letter}`, `\p{gc=L}`, `\p{sc=Greek}`,
  binary names (`\p{Alphabetic}`, `\p{Emoji}`), and
  the r85/r86 rewrites are untouched and still pass.
- Plain (non-regex) mode still escapes the query
  literally. Seeded scenes never open the editor
  find bar, so seeded frames are untouched. No
  parity re-measure; live surface, no seeded frame.

## Verification

- New test `regex_mode_property_names_match_js` in
  `src/file_find.rs`: JS category/script/binary names
  in and out of a class, `Cs`/`sc=Unknown` rewrites
  (incl. negated and in-class), and 17 Rust-only
  property names as `Bad pattern`.
- fmt/clippy/test outcome recorded in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/file_find.rs` + this doc). No shared files
  touched.

## Remains

- JS-only regex syntax still reports `Bad pattern`
  where v1 matches: lookaround, backreferences
  (`\1`, `\k<name>`), and
  `\p{Changes_When_NFKC_Casefolded}` (a JS binary
  property the Rust `regex` crate lacks, with no
  exact rewrite). A well-formed script value only
  JS's newer Unicode knows likewise still fails to
  compile here. Closing those needs a backtracking
  engine (e.g. fancy-regex) or fuller tables; not
  claimed here.
- Preview find-on-page (`preview/FindBar.tsx`, #439)
  still absent: it searches inside the preview
  webview's isolated world, which Rune's browser
  pane does not expose yet.
- Explorer folder/thread-root scope (and with it
  per-thread feature gating) still absent.
- Not release-ready: unsigned, Grope device test
  pending.
