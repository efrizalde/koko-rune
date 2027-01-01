# Composer r76: parked file/image uploads settle in their own draft

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r75.md` remaining list
("Non-paste parked uploads … still settle only
against live chips, so their parked state does
not advance until return") and the v1 closure
pattern r75 recorded for `Composer.tsx` (the
upload closure writes its own composer's
attachments even after switching away). No
seeded frame carries a parked upload, so parity
frames bound the surface, not this slice.

## Fixed

- **Parked success lands ready**: a file/image
  chip parked in another draft when its upload
  settles now takes the landed asset there —
  parked chip and stored copy, image flag from
  the stored media type (a converted image
  paints as an image whatever the pick's name
  claimed, as in the live settle) — instead of
  riding uploading until return, then failed
  across a restart. The parked-ready landing is
  now one helper shared with the r75 paste
  settle.
- **Parked failure marks the chip failed there**:
  the parked chip takes `Failed(reason)`, the
  stored copy already rides name-only so it
  restores failed across a restart, and the open
  draft hears no notice. The refusal reason has
  no per-draft surface to land on, so only the
  failed chip arrives on return — the same limit
  as a parked paste failure (r75); v1's
  `setError` waits in that composer.

## Verification

Test `parked_file_upload_settle_lands_in_its_own_draft`
(`src/main.rs`): parked success lands ready with
the image flag flipped by the stored media type,
stored copy included; parked failure marks the
chip failed, stored copy name-only, open draft
and its notice untouched. `rustfmt` on the
touched file, no drift outside the lane hunks;
`ohmyrust audit` 0 errors. Local
compile/clippy/test not run (shared 1.5 CPU, 12
lanes), so they are CI's gate, not claimed
locally. Parity vs `4dcaca7` refs not measured
in this lane; no parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip (a duplicate
  paste consumed while the first upload later
  fails restores the text once, not once per
  token as v1's `restorePastedText` does),
  read-only `AttachmentTextPreview`, branch
  notice: unchanged from r75's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r75.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r75.
- The announcer ticks with the open draft even
  under an overlay, where v1 unmounts it with
  the composer: unchanged from r75. A parked
  failure's refusal reason (paste or file) has
  no per-draft error surface to land on.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
