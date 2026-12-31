# Composer r69: large paste inside a code fence

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r68.md` remaining list and v1 source
at the pin (`composer/largePaste.ts`
`scanLargePaste`, `largePaste.test.ts`,
`packages/koko-client/src/composerTokens.ts`
`fencedCodeRanges`/`FENCE_LINE`).

## Fixed

- **Fenced-code exemption** (r68 remaining:
  "`scanLargePaste` guards"): a paste at or above
  `LARGE_PASTE_BYTES` landing inside a fenced code
  block in the draft now stays literal inline
  instead of converting to a `pasted-text.txt`
  chip — v1's reason verbatim: a chip inside a
  code sample would be literal and lose its
  position on send. The check reads the draft
  with the replaced selection removed and the
  paste point at the selection start, exactly as
  v1 builds `before` from the inserted range, and
  the point counts at both fence-range ends.
  Fence lines follow v1 `FENCE_LINE`: up to three
  leading spaces, quote/list prefixes (`> `,
  `- `, `1. `, …) each with up to three spaces,
  a run of 3+ backticks or tildes; a closing
  fence carries no info string and is at least
  as long as its opener; a backtick fence's info
  string cannot contain a backtick; an unclosed
  fence runs to the end of the draft. The secret
  catcher still wins first, and prose pastes
  convert exactly as before (r68 notice/names
  untouched).

Tests: `pasted_text` fence case (closed/unclosed
v1 cases, prose and after-close convert,
quote/list fences, short/info-carrying closers
stay open, backtick-in-info is inline code, four
spaces is indented code, tilde info may hold
backticks); the composer paste test now also
covers a large paste at a caret inside a fence
staying untaken with no chip. The pure module's
tests pass standalone (`rustc --test`); the full
crate build/test is CI's gate (shared CPU).

## Remaining (exact)

- Shift-paste inline shortcut (`scanLargePaste`
  `inline` flag): Rune's `on_input_paste` hook
  sees clipboard content, not the paste chord's
  modifiers, so there is nothing to read it from
  yet — unchanged from r68.
- No `@pastedN` inline token chip, no spoken
  announcer, failed large-paste upload keeps its
  failed chip + notice instead of v1's automatic
  inline restore, read-only
  `AttachmentTextPreview`, branch notice,
  window-close `releaseAll`: unchanged from
  r68's remaining list.
- Parity vs `4dcaca7` refs not measured in this
  lane; no parity number claimed.
