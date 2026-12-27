# Round 50 dock: hide-whitespace filter (vs 7d6028d)

Lane `feat/dock-r50`, base origin/main `3e9c4c7`.
Judge: v1 `7d6028d` (koko main re-verified at lane
start = pin/refs/bundled kokod) `dock/diffPatch.ts`
(`hideWhitespaceOnly`/`hunkIsWhitespaceOnly`/
`whitespaceHiddenLabel`) + `dock/Diff.tsx`
(FileDiffCard) + `diffPatch.test.ts`, read as text.

Basics audit: dock parity is at the text-AA floor
(r49: dock 95.1386 worst surface, editor-dark 94.28,
flat-flat zero token steps), editor save/find landed
r45, tabs/dirty dot/preview italic in place. The
biggest owed basic was the same dead-toggle shape as
r48: "Hide whitespace-only changes" persisted in
`diff.settings` and painted checked in the display
menu, but `diff_patch_body` never read it — toggling
it changed nothing on screen.

Landed:

- `dock_rpc::hide_whitespace_only`: whole
  whitespace-only hunks fold away (removed/added
  squeezed text equal, blank-line-only included);
  inside a mixed hunk a removed line paired
  positionally with the added line carrying the same
  squeezed text reads as one context line in the
  added spelling, old/new numbers exact, real changes
  around it stay put (v1 `ignoreWhitespaceLines`).
- `dock_rpc::whitespace_hidden_label`: v1 words and
  pluralization ("1 whitespace-only hunk and 2
  whitespace-only lines hidden.").
- Render in `diff_patch_body` (unified + split +
  word-diff all read the filtered rows): a file left
  with only whitespace paints "Only whitespace
  changes in this file." (11px, dim, padding 12, v1
  FileDiffCard); otherwise the hidden label paints
  under the body. Setting off = previous rows
  untouched. Find counts stay on raw patches, as v1.
- Unit test mirrors v1 `diffPatch.test.ts` whitespace
  cases (hunk folds, only-whitespace, mixed-hunk
  context numbers/spelling, label) plus blank-line
  fold and no-hunk edges.

Seeded scenes never open the diff tab and the default
is off, so seeded paint is unchanged by construction;
no Δ8 movement claimed, dock 95.1386 / editor-dark
94.28 stands. Gate: ohmyrust audit 0 errors, fmt
clean locally (local cargo test starved under the
12-lane swarm, killed); CI 52080263223 linux green
at `2b0bc41` (fmt/clippy `-D warnings`/test/snaps),
windows in progress at record.

Owed still (behaviors-r49 §5): rich-markdown/binary
diff previews, hunk stage/unstage + file verbs in
card, find-match row lighting in split, commit-history
picker, preview-tab semantics, editor autosave delay
slider / multi-buffer tabs / dock resize, notes page.

Not release-ready: unsigned, no device test.
