# Composer r68: paste notice, threshold, names

Judge: koko `4dcaca7` (v0.5.8). Evidence: the
`parity/composer/reference-4dcaca7/` frames
(draft + model-picker, dark/light — no paste
state is seeded, so they bound the surface, not
this slice), `docs/composer-r67.md` remaining
list, `docs/refs-4dcaca7.md` composer section,
and v1 source at the pin
(`composer/largePaste.ts`, `PasteNotice.tsx`,
`Composer.tsx` paste wiring).

Already landed before this lane, verified not
redone: queued-edit hold and pasted-text edit
(r67), plugin skill label plain "Plugin"
(`src/skill_text.rs` already returns it; the
refs doc's stale-label note predates that fix).

## Fixed

- **Large-paste threshold**: Rune converted at
  32 KiB; v1 `LARGE_PASTE_BYTES` is 4 KiB
  (`largePaste.ts`). A 4–32 KiB paste now
  attaches as a file instead of flooding the
  draft, secret catcher still winning first.
- **Paste notice** (r67 remaining: "no
  paste-notice system in Rune"): a converted
  paste raises the v1 notice row inside the
  pill — title, `{lines} · {bytes}` meta,
  one-line preview, Edit (once the upload
  lands, as v1's preview), Paste inline
  (text back into the draft at the caret,
  chip dropped), Keep file (notice only),
  remove. The noticed chip leaves the strip
  while the notice is up, so it has one row
  and one remove control, as v1.
- **Pasted-text names** (v1 `pastedTextName`):
  a second large paste is `pasted-text-2.txt`,
  then `-3`, case-insensitive against current
  chips, instead of colliding on
  `pasted-text.txt`. Numbered chips keep the
  pencil, meta and "Pasted text" title
  (`is_pasted_text_name`).

Tests: `pasted_text` name collision/recognition
case; the composer paste test now covers the
notice raising, the `-2` name, Keep file, and
Paste inline restoring the text.

## Remaining (exact)

- No `@pastedN` inline token chip in Rune: the
  attachment sends as a chip, not at the paste
  position in the draft (pre-existing; the
  notice's Paste inline restores at the caret,
  not the original range).
- No spoken announcer (`pasteNoticeSpoken.ts`)
  and no Shift-paste inline shortcut or
  fenced-code exemption (`scanLargePaste`
  guards): Rune's paste hook sees the clipboard
  content, not the inserted range or modifiers.
- A failed large-paste upload keeps its failed
  chip + notice (Paste inline is the recovery);
  v1 restores the text inline automatically.
- Notices are session state by attachment key:
  switching threads parks the chips, and a
  notice whose chip is parked does not paint
  until the chip is back; it is not persisted.
- Read-only `AttachmentTextPreview`, branch
  notice, window-close `releaseAll`: unchanged
  from r67's remaining list.
- Parity vs `4dcaca7` refs not measured in this
  lane; no parity number claimed.
