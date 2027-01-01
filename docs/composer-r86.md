# Composer r86: Edit copy from the text preview

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r85.md` remaining list ("Edit copy"/
"Edit as draft" from the preview, needs the full
`assetBytes` fetch) and v1 source at the pin
(`composer/AttachmentTextPreview.tsx` `edit`,
`composer/store.ts` `assetBytes`,
`composer/attached.ts` `editableAttachmentText`,
`Composer.tsx` passing `onSave` for draft chips).
Rune's r85 preview was read-only for a ready chip
whose bytes are not local (restored/borrowed), so
such a chip could be read but never edited, while
a local-text chip edits directly. No seeded frame
carries the preview footer button, so parity
frames bound the surface, not this slice.

## Gap (v1 behaviour)

- A draft chip's preview footer carries "Edit
  copy" (sent-message chips get "Edit as draft"
  instead; that leg stays owed). It shows only
  once the preview reads as text.
- Edit reads the full file (`GET /assets/{id}`,
  no Range — v1 `assetBytes`), never the bounded
  head: editing a truncated preview would save
  the head over the whole file.
- The full bytes must pass
  `editableAttachmentText` against
  `max(size, totalSize)`: short/long, NUL bytes,
  or non-UTF-8 refuse with their named line and
  the preview stays up. A failed fetch refuses
  with "Couldn't load the full file. Try again."
  While the fetch runs the button is busy and
  the dialog cannot close.
- Success opens the editor on the full text;
  Save uploads a new copy under the same
  name/media type and only then swaps the chip
  (the existing editor/save flow), so the
  borrowed upload never changes.

## Port

- `src/daemon.rs` (shared file, additive):
  `Command::AssetBytes` / `Event::AssetBytes` —
  the full `GET /assets/{id}` on its own thread
  like the head fetch, chunked/short-body
  handling mirroring it, no cap (v1 reads the
  whole body). Local endpoint only, as the head
  fetch is; the relay/machine leg stays owed
  with remote chips.
- `src/attached.rs`: `editable_attachment_text`
  was already ported and waiting; this wires it
  (its dead-code expectation goes).
- Wiring (`src/main.rs`): the preview remembers
  its chip key and the head's full size, the
  footer gains "Edit copy" beside the note, the
  settle validates and hands the full text to
  the existing `TextAttachmentEditor` (preview
  closes as the editor opens), refusals name
  themselves in the dialog and clear on retry,
  and a settle naming another asset or landing
  after close drops. Close stands down while
  the fetch is busy (v1 `close`).

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers): unchanged from r85.
- `@pastedN` inline token chip: unchanged from
  r85.
- Preview legs not built here: sent-message
  (transcript) chips and their "Edit as draft",
  and the remote-machine relay leg.
- Stray guards with no Rune surface yet
  (read-only composer, transcript selection,
  request-card focus): unchanged from r85.
