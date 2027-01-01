# r79 delegation pin/mention jump source-gone + composer focus (judge koko 4dcaca7 v0.5.8)

Base `ffd21ee`. v1 read at `4dcaca7` via `gh api`:
desktop `transcript/usePinJump.ts` (page older
history in via `pageInTarget`, then reveal; still
absent after paging to the start toasts `Source
gone. That message is no longer in this thread.`),
`transcript/pinJump.ts` (`pinRowIndex`: a target
naming a message lands only on the turn holding it,
`turnHoldsPin`; seq is the lookup only with no
message id — `pinJump.test.ts` `pin('gone')` is -1
even with its turn present), `nav/mentions.ts`
(`jumpToMention` focuses the composer in a microtask,
`focusThreadComposer`, draft intact; pin presses do
not focus), `find/jump.ts` (`pageInTarget`, max 400
pages), `transcript/store.ts` (`loadEarlier` pages
with `before_seq`), `packages/koko-client/src/
historyPaging.ts` (first page budget, older pages of
120), and daemon `crates/koko-store/src/
transcript_page.rs` (no limit = whole history, no
cursor). Closes r78's owed jump remainder as it
applies here: this app's bare `threads.get` already
loads whole history, so there is no older page to
walk — the missing pieces were the source-gone
verdict (the jump dropped silently, or polled
forever on an empty transcript) and the composer
focus, plus one anti-v1 landing r78 left: a gone
message landed on its surviving turn by turn id.

## Fixed

- **Exact landing** (`src/transcript.rs`):
  `message_jump_key` is v1 `pinRowIndex` exactly — a
  named message matches prompt/answer id only (a
  mid-turn user entry folds to its own turn here, so
  its id is a prompt id); seq only for a target
  naming no message. Turn/seq no longer stand in
  for a deleted message.
- **Absence proof** (`src/pals_detail.rs`):
  `PinJump` state machine (`step` → Drop/Land/Gone/
  Wait). Absent + connected queues one fresh full
  snapshot (`pending_open` re-open) and keeps
  polling; only a snapshot landing after that queue
  proves absence. A snapshot already on screen may
  predate the message and proves nothing. Offline/
  seeded, the loaded transcript is the whole of it.
  The jump also survives a Pal-pane remount
  (`ensure` reset), as v1's jump store lives outside
  the pane.
- **Source-gone toast + composer focus**
  (`src/main.rs`): proven absence paints v1's exact
  `Source gone. That message is no longer in this
  thread.` notice; a mention jump focuses
  `composer-editor` on the first tick on its thread,
  landed or not (v1 microtask), pin presses do not.
  Shared-file edits are these wirings plus the
  snapshot note in the `Transcript` event fold.
- Tests: `pin_jump_proves_absence_before_source_gone`
  (pals_detail: drop/land/wait, pre-jump and
  other-thread snapshots prove nothing, post-refetch
  snapshot is gone, offline is gone) and the r78
  landing test's gone cases now assert no row.

## Verification

- `rustfmt --edition 2024` on the touched files.
  CI on the pushed branch (run 53099847504, linux):
  `cargo fmt --check` and `cargo clippy --workspace
  --all-targets -- -D warnings` green (first push
  failed clippy's no-bool-params on the new
  signatures; fixed with two-variant enums), both
  jump tests pass, 1094 passed / 14 failed — the
  same 14 failures as base `ffd21ee`'s own CI
  (1093/14, dock/settings/terminal/paste/toasts,
  other lanes' surfaces), so this lane adds one
  passing test and no failure. Local targeted test
  compile was killed under 12-lane load; CI is the
  gate. No parity number claimed; no seeded scene
  covers a pin/mention jump. Not release-ready:
  unsigned, no device test.

## Owed

- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Problem-row fix buttons (r67).
- Daemon manual-unread marks
  (`threads.unread.set` with device id + read
  token, projects lane): until then the manual
  mark is this device's local record only, not
  synced, and another device's mark cannot show.
- Remote rows cannot be opened here, so a remote
  unread mark clears only when its row is read
  through whatever surface opens it; the mark
  itself matches v1 (r77).
- A snapshot fetched before the message existed but
  applied after the refetch was queued could still
  read as the absence proof; the window needs a
  reminder created and clicked while that fetch is
  in flight. v1's live blocks have the same shape.
