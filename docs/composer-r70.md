# Composer r70: failed large-paste upload restores inline

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r69.md` remaining list ("failed
large-paste upload keeps its failed chip + notice
instead of v1's automatic inline restore") and v1
source at the pin (`Composer.tsx` `addPastedText`).

## Fixed

- **Automatic inline restore on upload failure**:
  v1's `addPastedText` catch dismisses the paste
  notice and puts the pasted text back inline
  (`restorePastedText`), refusal named, "nothing
  is lost" — including after Keep file (kept
  pastes still restore; only an inline/remove
  before settle cancels, v1 `cancelledPastes`).
  Rune now tracks each converted large paste
  (key + original text) until its upload settles:
  success drops the tracking and the chip lands
  ready as before; failure drops chip + notice,
  inserts the original text at the caret, and
  names the daemon's refusal. The tracked
  original also backs Paste inline, so a
  NUL-bearing paste (whose chip carries no known
  text) inlines whole instead of vanishing.
- **Conversion that cannot start stays inline**:
  no daemon / daemon stopped / over the 25 MB
  cap previously landed a failed chip + notice;
  now the paste is not taken, the editor pastes
  the text inline as usual, and the refusal is
  named in the notice line (v1's budget refusal
  keeps the text inline with the error shown).
- A dropped/picked file that merely shares the
  `pasted-text.txt` name is not a conversion:
  its upload failure keeps the failed chip,
  draft untouched.

Restore lands at the caret, not the original
paste range — that position is the owed
`@pastedN` inline token chip, unchanged.

## Verification

Test `large_paste_upload_failure_restores_text_inline`:
Keep-then-fail restores + names refusal,
inline-then-fail restores nothing twice,
same-named dropped file keeps its failed chip,
success drops tracking and lands ready, no-daemon
paste not taken with refusal named. Local gate:
`cargo fmt --check` only (shared CPU, 12 lanes);
compile/clippy/test are CI's gate, not claimed
locally. Parity vs `4dcaca7` refs not measured
in this lane; no parity number claimed.

## Remaining (exact)

- Shift-paste inline shortcut, `@pastedN` inline
  token chip (restore position), spoken
  announcer, read-only `AttachmentTextPreview`,
  branch notice, window-close `releaseAll`:
  unchanged from r69's remaining list.
- A converted paste whose chip is parked in
  another thread's draft when its upload fails
  keeps its tracking but does not restore into
  the open draft (wrong thread); the parked
  chip's settle is the pre-existing parked-chip
  limit, not faked here.
- Duplicate large paste (same text already
  attached / still uploading): v1 points at the
  existing chip / keeps the paste inline with
  feedback; Rune still converts a second chip.
  Next owed composer gap.
