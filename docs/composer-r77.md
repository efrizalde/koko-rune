# Composer r77: parked upload refusals wait in their own draft

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r76.md` remaining list ("A parked
failure's refusal reason (paste or file) has no
per-draft error surface to land on") and v1
source at the pin (`Composer.tsx`: `failure` is
per-Composer `useState`, painted as
`composer-error` role=alert; `addPastedText`'s
catch and `addFiles`' catch call that
composer's `setError(problemLine(...))`, so a
refusal landing after a switch waits in its own
composer and paints on return). No seeded frame
carries a parked upload, so parity frames bound
the surface, not this slice.

## Fixed

- **Parked paste/file refusal parks with its
  draft**: `settle_paste_conversion` (parked
  failure) and `settle_parked_upload` (failure)
  now record the refusal under the parked
  draft's key (`draft_errors`, newest replaces
  older, as the live state would) instead of
  dropping it. The open draft still hears
  nothing.
- **Return paints it, leaving re-parks it**:
  `load_draft_attachments` — the funnel every
  draft switch already uses for chips — takes
  the arriving draft's parked refusal into
  `send_error` (the red line over the pill),
  and no parked line clears the leaving
  draft's, so a refusal never leaks across
  drafts. `stash_draft_attachments` parks the
  live line under the leaving key; a stash
  with no live line keeps a refusal already
  parked for that key. Session-only, as v1's
  component state; a restart drops it, and the
  failed chip / restored text still arrive via
  the stored draft as before.
- Live failures keep their existing surface
  (`rest.notice`); moving those to the
  composer error line is unchanged owed work,
  not this slice. Pal open paths that bypass
  the stash/load funnel (they also bypass chip
  parking) are likewise unchanged.

## Verification

Extended `parked_paste_upload_settle_lands_in_its_own_draft`
(refusal parked, open draft clean, return
paints it, an intervening no-line stash does
not erase it) and
`parked_file_upload_settle_lands_in_its_own_draft`
(return paints, leaving re-parks, another
draft sees nothing, return paints again).
`rustfmt` on the touched file. Local
compile/clippy/test not run (shared 1.5 CPU,
12 lanes), so they are CI's gate, not claimed
locally. Parity vs `4dcaca7` refs not measured
in this lane; no parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip (a duplicate
  paste consumed while the first upload later
  fails restores the text once, not once per
  token as v1's `restorePastedText` does),
  read-only `AttachmentTextPreview`, branch
  notice: unchanged from r76's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r76.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r76.
- The announcer ticks with the open draft even
  under an overlay, where v1 unmounts it with
  the composer: unchanged from r76.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
