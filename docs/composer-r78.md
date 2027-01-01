# Composer r78: duplicate paste restores once per paste

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r77.md` remaining list ("a duplicate
paste consumed while the first upload later fails
restores the text once, not once per token as v1's
`restorePastedText` does") and v1 source at the pin
(`Composer.tsx`: each large paste inserts its own
`@pastedN` token, duplicates included;
`restorePastedText` replaces every token with the
text). No seeded frame carries a duplicate paste,
so parity frames bound the surface, not this slice.

## Fixed

- **The conversion counts its pastes**:
  `paste_conversions` now carries how many pastes
  the chip stands for (1 at conversion, +1 per
  duplicate paste consumed while the upload is in
  flight — Rune has no token in the draft, so the
  count is the token tally).
- **Restore is per paste, everywhere it restores**:
  a failed upload puts back one copy per paste in
  the open draft and in a parked draft (stored copy
  included), and Paste inline does the same, as
  v1's token replacement does. The cancelled settle
  after an inline still adds nothing, and the
  spoken attached line still names the file's own
  byte size once, not per paste.

## Verification

Test `duplicate_paste_restores_once_per_paste`
(`src/main.rs`): three pastes of one text restore
three copies on failure; two pastes inlined restore
two and the cancelled settle adds none; two pastes
parked restore two copies into the parked (and
stored) draft, open draft untouched. `rustfmt` on
the touched file; `ohmyrust audit` 0 errors. Local compile/clippy/test not run
(shared 1.5 CPU, 12 lanes), so they are CI's gate,
not claimed locally. Parity vs `4dcaca7` refs not
measured in this lane; no parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip itself (token
  position on restore, a duplicate paste after the
  upload already landed, sending the attachment at
  its paste position), read-only
  `AttachmentTextPreview`, branch notice: unchanged
  from r77's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r77.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r77.
- The announcer ticks with the open draft even
  under an overlay, where v1 unmounts it with
  the composer: unchanged from r77.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
