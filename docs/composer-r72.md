# Composer r72: shift-paste stays inline

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r71.md` remaining list
("Shift-paste inline shortcut") and v1 source at
the pin (`Composer.tsx` paste chord +
`pasteText(inline)`, `composer/largePaste.ts`
`scanLargePaste` inline guard,
`platform/keys.ts` `isPrimaryChord`).

## Fixed

- **Shift with the paste chord keeps text
  inline**: v1's `scanLargePaste` returns null
  for an inline paste, so even a large text
  lands in the draft as-is, no chip, no notice,
  no duplicate feedback. Rune's editor key
  preview now reads the chord (primary modifier,
  Shift either way, Alt and the other command
  key excluded, as `isPrimaryChord` with Shift
  `any`) and remembers Shift in
  `paste_inline_pending` (v1
  `pasteInlinePending`); the paste intake takes
  the flag, so it covers exactly that paste,
  and a plain chord clears a stale flag from a
  paste that never landed.
- **Files and images still attach under
  Shift**: v1 tries `pasteAttachments` before
  the text half, so only text goes inline; the
  flag is still taken by that paste. The secret
  catcher still scans the inlined text through
  the normal draft edit, as in v1.

## Verification

Test `shift_paste_stays_inline`: chord reading
(plain, Shift, Alt/AltGr, Super, bare V), a
large shift paste not taken with no chip or
upload and the flag consumed, the next plain
paste of the same text converting, a shift
re-paste of attached text staying inline with
no duplicate feedback, and an image under
Shift still attaching. `cargo fmt` clean;
local `cargo clippy --tests -D warnings` did
not finish in 30 minutes on the shared CPU
(12 lanes compiling), so compile/clippy/test
are CI's gate, not claimed locally. Parity vs
`4dcaca7` refs not measured in this lane; no
parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip (a duplicate
  paste consumed while the first upload later
  fails restores the text once, not once per
  token as v1's `restorePastedText` does),
  spoken announcer, read-only
  `AttachmentTextPreview`, branch notice,
  window-close `releaseAll`: unchanged from
  r71's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r71.
- Shift-paste through the stray-typing redirect
  (paste chord with focus off the composer)
  rides that surface, which Rune does not have
  yet; the focused chord above is the landed
  half. Rich-link restore for a plain paste
  (v1 `pasteRich.ts`) is likewise still owed;
  Rune's intake is plain text either way, so
  the Shift half already matches v1.
