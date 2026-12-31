# Composer r71: duplicate large paste

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r70.md` remaining list ("Duplicate
large paste … Next owed composer gap") and v1
source at the pin (`Composer.tsx` `addPastedText`,
`composer/attached.ts` `contentHash` /
`alreadyAttachedText`).

## Fixed

- **Same text already attached or uploading**:
  v1 hashes the paste (SHA-1) and, on a match
  with an attached or pending chip, places that
  chip's token instead of converting again, with
  "`{label}` is already attached." feedback.
  Rune chips carry no hash or `@pastedN` label,
  so identity compares the chip's known text —
  and the tracked original for a NUL-bearing
  paste whose chip carries none — and the
  feedback names the chip file
  ("pasted-text.txt is already attached."). The
  paste is consumed, no second chip, upload, or
  notice. Only a pasted-text chip matches: a
  picked file carries no hash in v1, so its text
  pasted large still converts; a failed chip
  holds nothing and never matches. An edited
  chip matches its saved text, as v1 rehashes
  on save.
- **Cancelled while still uploading**: v1 keeps
  the re-paste inline with feedback rather than
  naming a chip that may never land. Rune now
  remembers an inlined/removed conversion until
  its upload settles (v1 `cancelledPastes`,
  including removal from the strip after Keep
  file): the re-paste is not taken, the editor
  pastes it inline, and the feedback uses the
  fresh name computed over the occupied names,
  the cancelled chip's included, exactly as v1
  computes it before the duplicate check. The
  settle frees the name and text to convert
  again.

## Verification

Test `duplicate_large_paste_points_at_the_existing_chip`:
duplicate while uploading and after landing
consumed with one chip, no second upload,
feedback named; a picked file's text still
converts; cancelled-then-re-pasted stays inline
with the occupied-name feedback, and converts
again after the cancelled upload settles.
`already_attached_text` pinned to v1's
`attached.test.ts` string. Local gate in the
commit; CI runs the full gates. Parity vs
`4dcaca7` refs not measured in this lane; no
parity number claimed.

## Remaining (exact)

- Shift-paste inline shortcut, `@pastedN` inline
  token chip (a duplicate paste consumed while
  the first upload later fails restores the text
  once, not once per token as v1's
  `restorePastedText` does), spoken announcer,
  read-only `AttachmentTextPreview`, branch
  notice, window-close `releaseAll`: unchanged
  from r70's remaining list.
- A pasted-text chip restored or borrowed with
  no local text (v1 keeps its hash in the draft)
  cannot be matched, so its text pasted large
  converts a second chip; a chip parked in
  another thread's draft is not matched either
  (v1 checks only the open draft, as here).
