# Composer r73: paste notice spoken announcer

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r72.md` remaining list ("spoken
announcer") and v1 source at the pin
(`composer/pasteNoticeSpoken.ts` + its test,
`PasteNotice.tsx` `PasteNoticeAnnouncer`,
`Composer.tsx` offer sites). The seeded
`parity/composer/reference-4dcaca7/` frames
(draft + model-picker) carry no paste state, so
they bound the surface, not this slice; the
announcer is zero-size and absolute, so pill
geometry is unchanged.

## Fixed

- **Results are spoken**: the notice row mounts
  beside the editor while focus stays there, so
  a screen reader heard nothing when a paste
  became a file or its undo landed. Rune now
  offers v1's five lines — attached (with the
  byte size), kept, back inline, removed,
  restored — through a zero-size polite live
  region (`paste-notice-announcer`, v1 testId)
  mounted with the pill whether a notice is
  showing or not. Rune chips carry no
  `@pastedN` token, so a line names the chip
  file, as the duplicate feedback already does;
  the pasted text itself never enters a line.
- **Timing matches v1**: attached waits for the
  upload to settle; Keep file during the upload
  holds its line (`keptPastes`), so a failure
  speaks restored, never kept, and a success
  speaks kept; Paste inline / Remove speak at
  once and the cancelled settle adds nothing.
  The strip's remove stays silent, as in v1.
- **Queue**: lines queue per draft (v1 identity
  is pane + draft key, or machine + thread;
  Rune has one composer, so the draft key is
  the identity), so a line offered just before
  switching threads speaks on return, in that
  draft only — including a parked chip whose
  upload settles while another draft is open.
  Each line clears first, lands 50ms later,
  finishes 150ms after its claim, so a repeat
  speaks again; leaving before delivery hands
  the line back, leaving after it drops it.

## Verification

Tests `paste_spoken_lines_name_the_chip_never_the_text`
and `paste_spoken_queue_waits_for_its_own_composer`
(`src/pasted_text.rs`, v1's test cases) plus
`paste_notice_results_are_spoken` (settle,
keep-held, inline-cancelled, keep-then-fail,
remove). `cargo fmt` clean on the touched files
(it also reformats `src/transcript.rs` on this
tree; that drift was reverted, not shipped).
Local targeted `cargo test` did not finish in
34 minutes on the shared CPU (12 lanes
compiling), so compile/clippy/test are CI's
gate, not claimed locally. `ohmyrust audit`:
the tree's one error is pre-existing
(`src/settings.rs` `PROD_UNWRAP`); this lane
adds no error. Parity vs `4dcaca7` refs not
measured in this lane; no parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip (a duplicate
  paste consumed while the first upload later
  fails restores the text once, not once per
  token as v1's `restorePastedText` does),
  read-only `AttachmentTextPreview`, branch
  notice, window-close `releaseAll`: unchanged
  from r72's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r72.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r72.
- A converted paste parked in another draft
  whose upload fails still does not restore
  (r70 limit), so it speaks no restored line;
  a parked success queues its attached/kept
  line for that draft. The announcer ticks
  with the open draft even under an overlay,
  where v1 unmounts it with the composer.
