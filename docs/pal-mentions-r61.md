# Pal mentions in composer — r61 lane 3

Port of v1 `fcd3d08` #2266 (tag Pals in regular
threads), composer side only. The transcript
consultation row/popover is lane 4.

## Ported

- `src/pal_mentions.rs`: `threads.pal_mentions.v1`
  gating, `koko://pal/<id>` path + protocol UUID
  validation (`parse_pal_mention_path`), mention
  part, `@"Name"` token references (same-name
  disambiguation, reuse on re-pick), structured
  parts in place (token boundaries, fenced code
  stays literal, plain `@Name` never extracts),
  `extractPalMentions` dedupe, sendable mentions
  (UUID-valid only, so the field always
  deserializes), `@pal:`/`@pals:` prefixes, Pals
  first in `MENTION_KINDS`, `rankMentionPals`
  scoring (name/description, hidden until named,
  MRU → pinned → activity → name), recent-mention
  MRU (20, persisted `pal-recent-mentions.json`),
  references persisted per draft key
  (`pal-mention-refs.json`), token kind/label/icon
  (`pal` → spark, quoted label unwraps).
- Composer (`src/main.rs`): `@` list in regular
  threads only (not a Pal's own thread, not a new
  chat, not a group), listing the thread machine's
  active Pals (remote threads list that computer's
  Pals, never mixed); 20px avatar rows, section
  label, description / duplicate-name `Pal · <id6>`
  tail, attached check, empty lines (`No matching
  Pals` / `No Pals on this machine`); ↑/↓, Enter/
  Tab pick, Escape dismisses, spaced multi-word
  queries continue from the open `@`; pick inserts
  the token, holds the reference, records the MRU;
  picked tokens paint as spark chips above the
  editor (press removes the token).
- Send: mention parts ride in place, `pal_mentions`
  rides `threads.send` only (omitted when empty),
  tagged sends go direct even while the primary
  agent runs (never queue/steer), MRU recorded at
  dispatch. Queued-follow-up edits carry the
  structured parts too.
- `request_insert_pal_mention` entry for lane 4
  (participants popover / consultation reply):
  lands at the caret when that thread's composer
  shows, else waits for it (`waitingChips`).

## Tests

`pal_mentions` unit tests mirror
`palMentions.test.ts` (kinds/prefixes, token
helpers, gating + MRU ranking, structured
extraction vs plain text) plus protocol path
validation, trigger rules, and MRU caps. Daemon
send-shape test covers the `pal_mentions` field
and mention part, and its omission on queue.

## Named deltas / gaps

- The `@` list carries Pals only; thread/note/
  task/file/folder/project/model/plugin kinds and
  the filter chips have no Rune list yet (skill
  list precedent). Their `@note:`-style prefixes
  close the Pal list rather than searching Pals.
- Picked tokens paint as a chip row + token text
  in the draft, not an inline chip editor (skill
  tokens paint the same way today).
- References persist in their own app-root file,
  not inside the draft document.
- Stop/retry of running consultations and the
  `starting` exclusion for tagged pending sends
  ride with lane 4's consultation surface; the
  composer stop button is unchanged here.
- A tagged send on `threads.create` cannot occur
  (the list needs an existing thread); the field
  is omitted there regardless.
