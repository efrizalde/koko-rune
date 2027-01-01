# Composer r75: parked paste settle lands in its own draft

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r74.md` remaining list ("a
converted paste parked in another draft whose
upload fails still does not restore (r70
limit), so it speaks no restored line") and v1
source at the pin (`Composer.tsx`
`addPastedText`: the catch dismisses the
notice, `setText` restores the text, and the
spoken line offers to that composer's identity
— the closure writes its own draft even after
switching away). No seeded frame carries a
parked paste, so parity frames bound the
surface, not this slice.

## Fixed

- **Parked failure restores into its own
  draft**: a converted large paste whose chip
  is parked in another draft when its upload
  fails now drops the parked chip and its
  notice, appends the original text to that
  draft (free draft, thread rows, a Pal's held
  draft, and the stored draft a return reads —
  every copy, so the poll sync cannot overwrite
  it stale), drops the stored chip copy so no
  failed chip resurrects on return, and queues
  the restored spoken line for that composer.
  The open draft is untouched. Append, not
  caret/token position: a parked draft has no
  caret, and the position is the owed
  `@pastedN` token chip.
- **Parked success lands ready**: the generic
  upload settle only reaches live chips, so a
  parked converted paste stayed uploading in
  its draft (and name-only/failed in the stored
  copy across a restart) even though its
  attached/kept line queued. The parked chip
  and its stored copy now take the landed
  asset at settle.

## Verification

Test `parked_paste_upload_settle_lands_in_its_own_draft`
(`src/main.rs`): parked failure restores into
the parked free draft and its stored copy, open
draft untouched, parked + stored chips and
notice dropped, restored line queued and shown
for that draft only; parked success lands the
parked and stored chips ready. `cargo fmt` on
the touched file; `ohmyrust audit` 0 errors.
Local compile/clippy/test
not run (shared 1.5 CPU, 12 lanes), so they
are CI's gate, not claimed locally. Parity vs
`4dcaca7` refs not measured in this lane; no
parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip (a duplicate
  paste consumed while the first upload later
  fails restores the text once, not once per
  token as v1's `restorePastedText` does),
  read-only `AttachmentTextPreview`, branch
  notice: unchanged from r74's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r74.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r74.
- The announcer ticks with the open draft even
  under an overlay, where v1 unmounts it with
  the composer: unchanged from r74. A parked
  failure's refusal reason has no per-draft
  error surface to land on, so only the
  restored text and spoken line arrive on
  return; v1's `setError` waits in that
  composer.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
- Non-paste parked uploads (file/image chips
  parked in another draft) still settle only
  against live chips, so their parked state
  does not advance until return; this lane
  closed the converted-paste half.
