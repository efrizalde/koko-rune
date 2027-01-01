# Composer r80: restored pasted chip matches by kept hash

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r79.md` remaining list ("A
pasted-text chip restored or borrowed with no
local text cannot be matched for the duplicate
check") and v1 source at the pin
(`composer/attached.ts` `contentHash` is SHA-1
hex; `Composer.tsx` `addPastedText` matches
`a.hash === hash`, the draft keep writes each
attachment's `hash`, and `saveAttachmentText`
rehashes on save). No seeded frame carries a
restored paste, so parity frames bound the
surface, not this slice.

## Fixed

- **The chip keeps its hash**: conversion sets
  `Attachment.hash` (SHA-1 hex, v1
  `contentHash`, via the `ring` already in the
  tree), an editor save rehashes the saved
  text, and `stored_attachments` carries it
  into the stored draft and the stash as
  `hash`, written only when set — a picked
  file carries none, as in v1. Restoring a
  draft or a stash entry brings it back with
  the chip, whose text stays non-local.
- **Duplicate paste matches it**: the
  large-paste duplicate check now compares
  the paste's hash first, so the same text
  pasted large against a restored chip is
  consumed with the already-attached feedback
  instead of converting a second chip. The
  known-text and tracked-original matches are
  unchanged, and a failed chip still never
  matches. An editor save onto another chip's
  kept hash refuses as already attached, as
  v1's `others.some(hash)` does.
- `stash_current` now reuses
  `stored_attachments` instead of its own
  copy of the mapping, so the hash (and any
  future field) cannot drift between them.

## Verification

Tests `content_hash_is_v1_sha1_hex`
(`src/pasted_text.rs`, SHA-1 vectors),
`restored_pasted_chip_matches_duplicate_by_kept_hash`
(`src/main.rs`: convert, settle, stored draft
through its persisted JSON, restore with no
local text, duplicate consumed with feedback
and no second chip/upload, a different large
paste still converts), and the stash
round-trip now asserts the kept hash
(`src/stash.rs`). Targeted run and CI verdict
recorded in the lane report; parity vs
`4dcaca7` refs not measured in this lane, no
parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip itself (token
  position on restore, a duplicate paste after
  the upload already landed, sending the
  attachment at its paste position), read-only
  `AttachmentTextPreview`, branch notice:
  unchanged from r79's remaining list.
- A chip borrowed from a queued edit or a
  declined-question return carries no hash
  source in Rune (the daemon parts hold none),
  so it still cannot be matched; a chip
  restored from a draft stored before this
  lane likewise has no kept hash until it is
  converted or edited again.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r79.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
