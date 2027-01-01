# r78 delegation mention/pin jump landing by identity (judge koko 4dcaca7 v0.5.8)

Base `86aba80`. v1 read at `4dcaca7` via `gh api`:
desktop `nav/mentions.ts` (`jumpToMention` settles
the reminder, opens the group thread, and requests
the pinned-message landing with the reminder's
`message_id` + `turn_id` + `seq` + `role`),
`transcript/pinJump.ts` (`pinRowIndex`: the turn
holding the message by `message_id` — prompt, answer
`messageId`, or a mid-turn user block, v1
`turnHoldsPin` — and an `assistant` target lands on
the answer's first piece, not the turn's main row;
seq is the lookup only for a target with no message
id), `transcript/pinJump.test.ts` (prompt → turn
row, answer → first piece, seq-only answer → first
piece, unloaded pin → no row), and
`packages/koko-client/src/transcript.ts` (answer
`messageId` is the assistant entry's `id`). Closes
r77's owed mention jump landing: the jump carried
seq alone and matched only the user/assistant seq,
so it landed on the whole turn row (prompt + work
above the answer) and missed whenever the event seq
was not the folded row's seq.

## Fixed

- **Answer identity on the fold**
  (`src/transcript.rs`): `Turn.assistant_id` captures
  the latest assistant entry's `id` (v1 answer
  `messageId`), beside the prompt's `id`.
- **Identity landing** (`src/transcript.rs`):
  `MessageJump { message_id, turn_id, seq, role }`
  (v1 `JumpTarget`) and `message_jump_key` resolve
  message id first, then turn id, then seq; an
  assistant target lands on the `assistant-{idx}`
  body row, anything else on the `turn-{idx}` main
  row. `jump_to_message` replaces `jump_to_seq`.
- **Whole target carried** (`src/main.rs`,
  `src/pals_detail.rs`): `jump_to_mention` passes the
  reminder's identity, and the pinned-message press
  passes the pin's — the same shared landing v1
  uses, so pins gain the exact landing too instead
  of seq alone. Shared-file edits are these wirings
  plus the pin-press test expectation.
- Test: `message_jump_lands_by_identity_like_v1`
  (transcript: prompt/answer/second-prompt by id
  with seq disagreeing, turn-id fallback, gone
  target no row, seq-only prompt vs answer rows).

## Verification

- `rustfmt --edition 2024` on the touched files.
  Compile/test result recorded in the lane return;
  12 lanes on 1.5 shared CPUs, so CI on the pushed
  branch is the full gate. No parity number
  claimed; no seeded scene covers a mention jump.
  Not release-ready: unsigned, no device test.

## Owed

- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Problem-row fix buttons (r67).
- Daemon manual-unread marks
  (`threads.unread.set` with device id + read
  token, projects lane): until then the manual
  mark is this device's local record only, not
  synced, and another device's mark cannot show.
- Jump older-history paging + source-gone toast
  (v1 `usePinJump` pages in, then toasts
  `Source gone…`); here a loaded transcript without
  the turn still drops the jump silently, and the
  composer focus on arrival (v1
  `focusThreadComposer`) is not taken.
- Remote rows cannot be opened here, so a remote
  unread mark clears only when its row is read
  through whatever surface opens it; the mark
  itself matches v1 (r77).
