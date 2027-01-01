# r85 find: editor regex mode speaks JS RegExp (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`dock/fileFind.ts` (`findMatches` builds
`new RegExp(bounded, "gu" + (caseSensitive ? "" : "i"))`)
and `dock/FileEditor.tsx` (find bar). The r84 remains
are still blocked/dock-wide (preview find-on-page needs
a Rune webview API; folder/thread-root scope), so this
lane audited the editor find math against v1 and found
the regex dialect itself diverging: ours fed the user
pattern straight to the Rust `regex` crate.

## Gap fixed

- **JS classes matched Unicode.** In JS, `\d` and `\w`
  are ASCII and `\s` is the JS whitespace set (takes
  U+FEFF, not U+0085); Rust's are Unicode, so `\d`
  matched Arabic-Indic digits, `\w` matched `é`, and
  `\s` matched NEL but not a BOM. `\b`/`\B` are ASCII
  boundaries in JS, Unicode in Rust. Now `js_pattern`
  in `src/file_find.rs` rewrites the user pattern
  before compiling: `\d`/`\D`/`\w`/`\W`/`\s`/`\S`
  (inside and outside character classes, nested-class
  negation included), and `(?-u:\b)` / `(?-u:\B)`.
- **`.` and `$` were Rust-flavoured.** JS `.` excludes
  every line terminator (`\n`, `\r`, U+2028, U+2029),
  Rust's only `\n`; JS `$` with no `m` flag is
  end-of-text only, Rust's also matches before a
  trailing newline, so `foo$` matched `foo\n`. Both
  now rewrite (`.` to the negated terminator class,
  `$` to `\z`); escaped and in-class forms are
  untouched.
- **`[]`, `[^]`, `\cX`.** JS closes `[]` as an empty
  (never-matching) class and `[^]` as any-char; Rust
  reads on for the closing bracket and errors. JS
  `\cX` is a control escape Rust does not know. All
  three now translate. A range touching a class
  escape (`[\d-z]`) is a JS `u`-flag error and now
  reports `Bad pattern` instead of matching
  digits-through-`z`.

## Checked, already matching

- Plain (non-regex) mode still escapes the query
  literally; whole-word boundary checks, match cap,
  count/`Bad pattern` surface, replace expansion, and
  go-to-line were already v1-shaped and are untouched.
- Seeded scenes never open the editor find bar, so
  seeded frames are untouched. No parity re-measure;
  live surface, no seeded frame.

## Verification

- New test `regex_mode_speaks_js_not_rust_regex` in
  `src/file_find.rs`: ASCII `\d`/`\w` (also in-class
  and negated), JS `\s` set, ASCII `\b`, `.` over
  `\r`/U+2028, `$` at a trailing newline, `[]`,
  `[^]`, `\cA`, `[\d-z]` as `Bad pattern`, and plain
  mode staying literal.
- fmt/clippy/test outcome recorded in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/file_find.rs` + this doc). No shared files
  touched.

## Remains

- JS-only regex syntax still reports `Bad pattern`
  where v1 matches: lookaround, backreferences
  (`\1`, `\k<name>`), and identity escapes JS accepts
  but Rust rejects (and vice versa, e.g. Rust's
  `(?i)` inline flags, which JS rejects). Closing
  that needs a backtracking engine (e.g. fancy-regex)
  or a fuller translator; not claimed here.
- Preview find-on-page (`preview/FindBar.tsx`, #439)
  still absent: it searches inside the preview
  webview's isolated world, which Rune's browser pane
  does not expose yet.
- Explorer folder/thread-root scope (and with it
  per-thread feature gating) still absent.
- Not release-ready: unsigned, Grope device test
  pending.
