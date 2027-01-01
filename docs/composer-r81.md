# Composer r81: rich paste restores links

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r80.md` remaining list
("rich-link restore for a plain paste") and v1
source at the pin (`composer/pasteRich.ts`
`restorePastedLinks` + its test, `Composer.tsx`
`pasteText`: an ordinary paste reads both
clipboard flavors, Shift pastes the plain
flavor as-is, files/images attach first, and
the insert then runs the secret and large-paste
scans). Rune's clipboard content already
carries the HTML flavor (`content.html()`), so
no upstream blocker. No seeded frame carries a
paste, so parity frames bound the surface, not
this slice.

## Fixed

- **`src/paste_rich.rs` is `pasteRich.ts` 1:1**:
  the tolerant HTML fragment tree (comments
  dropped, implicit `li`/`p` closes, void and
  skip sets), the entity table and numeric
  forms, inline Markdown (links with the
  http/https/mailto/tel gate, strong/em/del/
  code, `br`, image alt), list rendering
  (ordered start/value, checkbox markers,
  nesting), headings, blockquotes, `hr`, table
  refusal, and the line-for-line flavor match
  that allows one plain-flavor list marker or
  checkbox and a heading/quote prefix, so a
  marker typed as content survives. Bounds
  match v1 (plain 256K, HTML 1M UTF-16 units);
  a lone-surrogate numeric entity stays literal
  (no Rust char for it).
- **The composer reads the restored text**:
  `paste_into_composer` computes the restored
  Markdown for an ordinary paste and every step
  below reads it, as v1's `edit` insert does —
  the prompt-link check, the secret scan, and
  the large-paste conversion (a large rich
  paste chips the Markdown, hashed and tracked
  as such, so a duplicate rich paste matches).
  Shift still pastes the plain flavor inline
  with no restore, and files/images still
  attach first. A restored paste that lands
  inline (small, secret-held, fenced, a
  cancelled duplicate, or a conversion that
  cannot start) inserts the Markdown at the
  selection instead of letting the editor paste
  the plain flavor; a plain paste is unchanged
  (the editor's own insert).

## Verification

`src/paste_rich.rs` tests are v1's
`pasteRich.test.ts` cases verbatim (numbered
and bulleted lists, markers not doubled, typed
markers kept, linkless/disagreeing flavors
plain, nested lists with start, unsafe targets,
entities and wrapped app markup), plus
`rich_paste_restores_links_as_markdown`
(`src/main.rs`: restore lands in the draft,
Shift and disagreeing flavors stay the
editor's plain insert, a large rich paste chips
the Markdown). CI run 53127644755 linux job
green: `cargo fmt --check`, `cargo clippy
--workspace --all-targets -- -D warnings`,
`cargo test --workspace`, and the JS/TS +
Python gate; `ohmyrust audit` 0 errors. Parity
vs `4dcaca7` refs not measured in this lane,
no parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip itself (token
  position on restore, a duplicate paste after
  the upload already landed, sending the
  attachment at its paste position), read-only
  `AttachmentTextPreview`, branch notice:
  unchanged from r80's remaining list.
- A chip borrowed from a queued edit or a
  declined-question return carries no hash
  source in Rune (the daemon parts hold none),
  so it still cannot be matched; a chip
  restored from a draft stored before r80
  likewise has no kept hash until it is
  converted or edited again.
- Shift-paste through the stray-typing redirect:
  unchanged from r80. Rich restore now rides
  the focused paste; the redirect surface
  itself is still owed.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
