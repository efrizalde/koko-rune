# r86 find: editor regex validity speaks JS `u` flag (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/dock/fileFind.ts` (`findMatches` builds
`new RegExp(bounded, "gu" + (caseSensitive ? "" : "i"))`,
`Bad pattern` on throw). The r85 remains named this
exact slice — identity escapes JS accepts but Rust
rejects, and vice versa (e.g. Rust's `(?i)` inline
flags, which JS rejects) — so this lane closed the
validity half of the dialect gap r85 opened. JS
semantics cross-checked against Node's RegExp `gu`
(not v1 code; nothing JS added to the repo).

## Gap fixed

- **`\/` was `Bad pattern`.** A JS identity escape
  Rust's `regex` rejects. Now `js_pattern` in
  `src/file_find.rs` rewrites it to `/`.
- **Rust-only escapes matched.** `\a`, `\e`, `\A`,
  `\z`, `\h`, `\-`/`\ ` outside a class, `\pL`
  (Rust single-letter property), `\x{41}` (Rust
  brace hex), and `\01` all matched or compiled
  here; JS `u` mode throws on every one. The
  translator now admits only JS's named escapes
  (`\B`/`\k`/digit backreferences outside a class
  only, `\-` inside only) plus syntax-character
  identity escapes, and reports the rest as
  `Bad pattern`, as v1 does.
- **Rust-only groups matched, JS named groups
  didn't.** `(?i)foo`, `(?s).`, `(?P<n>a)` compiled
  here, throw in JS; JS's `(?<n>a)` reported
  `Bad pattern` here. A `(?` group now must open
  `(?:`, `(?=`, `(?!`, or `(?<…`, and a named
  group rewrites to Rust's `(?P<n>` spelling
  (lookaround still fails to compile, as before).
- **Class literals diverged silently.** `[` inside
  a class is a JS literal set member, Rust's
  nested/POSIX class — `[[:alpha:]` is the set
  `[`, `:`, `a`, `l`, `p`, `h` in v1, and
  `[[:alpha:]]` is a JS error (lone `]`). User `[`
  in a class now escapes to `\[`, and a lone
  `]`/`}` outside a class/quantifier reports
  `Bad pattern` instead of matching literally.
  `&&` inside a class is two literal `&`s in JS,
  Rust set intersection otherwise (`[a&&b]`
  matched nothing); the second `&` now escapes.

## Checked, already matching

- Non-capturing groups, `\p{…}` property escapes,
  `{n,m}` quantifiers,
  and the r85 rewrites (`\d`/`\w`/`\s`/`\b`, `.`,
  `$`, `[]`/`[^]`, `\cX`, class-escape ranges) are
  untouched and still pass.
- Plain (non-regex) mode still escapes the query
  literally. Seeded scenes never open the editor
  find bar, so seeded frames are untouched. No
  parity re-measure; live surface, no seeded frame.

## Verification

- New test `regex_mode_validity_matches_js_u_flag`
  in `src/file_find.rs`: `\/`, `[\-]`,
  `[[:alpha:]` as a literal set, `[a&&b]` matching
  `&`/`a`/`b`, `(?:a)`, `(?<n>a)`, `\p{L}`, `a{2}`,
  and 17 Rust-only patterns as `Bad pattern`.
- fmt/clippy/test outcome recorded in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/file_find.rs` + this doc). No shared files
  touched.

## Remains

- JS-only regex syntax still reports `Bad pattern`
  where v1 matches: lookaround, backreferences
  (`\1`, `\k<name>`). Closing that needs a
  backtracking engine (e.g. fancy-regex) or a
  fuller translator; not claimed here.
- Property-escape names inside `\p{…}` still follow
  Rust's table, not JS's (e.g. `\p{gc=L}` compiles
  here, throws in JS; some JS names may not).
- Preview find-on-page (`preview/FindBar.tsx`, #439)
  still absent: it searches inside the preview
  webview's isolated world, which Rune's browser
  pane does not expose yet.
- Explorer folder/thread-root scope (and with it
  per-thread feature gating) still absent.
- Not release-ready: unsigned, Grope device test
  pending.
