# Composer/transcript r56 — queued merge gate + attachment-order confirmation

Lane `feat/composer-r56`, base `origin/main`
`bf2682a` (r55 merged). Judge: koko `a29d4c6`
(`ComposerTray.tsx`, `packages/koko-client/src/queueMerge.ts`
read as text). Audit: the tray already carries
move (buttons + Alt+Arrow), edit, pause, remove and
the r55 hover Steer pill; the owed depth was merge —
rune merged any adjacent pair immediately, where v1
gates the pair and confirms first when an attachment
would change paragraph (r55 owed list, behaviors-left
§4). This lane ports that. Scroll paths untouched.

## v1 record (a29d4c6)

- `canMergeQueued`: merge offered only when both rows
  share a paused state (a merge must not unpause or
  pause) and neither carries a `thread_message`,
  `agent_results` or `system_row` part (relayed /
  delegated / Koko-added rows keep their delivery
  semantics; the daemon refuses the same sources).
  The tray also hides merge while either row is the
  one being edited.
- `mergeConfirmation`: confirm first when editing the
  merged message would move an attachment to another
  paragraph — an attachment before text in its own
  message, or the later message opening with an
  attachment over the first message's text. The
  dialog (430 wide) is titled "Merge these
  follow-ups?", explains the paragraph move, and
  numbers the exact send order (`Text: <first line,
  57+ellipsis past 60>`, `Image: <name>`, `File:
  <name/path>`, bare `Image` for inline media).
  Cancel / primary Merge; busy holds both and
  Escape while `queue.merge` flies; success closes,
  refusal keeps it up and reports "Unable to merge
  follow-ups".

## Ported

- `features::can_merge_queued` +
  `features::merge_confirmation`: pure ports of
  `queueMerge.ts` over the held message JSON
  (truncation counts chars where v1 counts UTF-16
  units; identical for BMP text).
- `queued_row`: merge button gated on the pair and
  on neither row being edited (was: any row past the
  first, editing check on itself only); a pair
  needing confirmation opens the dialog instead of
  sending.
- `queue_merge_overlay`: v1 copy verbatim, numbered
  order re-read from the live queue each frame (a
  row that left takes the dialog with it), Cancel /
  Merge through the shared dialog buttons (kit sm
  height, v1 lg — named deviation), busy label
  "Merging…", Escape closes when not busy.
- Settle: `queue.merge` success closes the dialog;
  refusal keeps it up unbusied and the tray error
  line now reads "Unable to merge follow-ups.
  <reason>" (was the generic queue line); re-read
  either way, as before.
- Seeded `queued-tray{,-dark}`: row c (paused
  against unpaused b) no longer mounts a hidden
  merge button; at-rest paint unchanged (actions
  hidden since r55), no parity number claimed.

## Left (named, not hidden)

- Queued-row tails: image thumbnail / paperclip
  trailing (still `+N` text), reveal motion, Steer
  tip/shortcut caps, subagent/task/helper tray
  sections (daemon data not held), structured
  update previews, steer toasts.
- Image viewer markup + attach-region, stall probe,
  named `time_zone` conversion, attachment budget,
  `@`/`#` completion lists (r55 list stands).
- Not release-ready: unsigned, no device test,
  scroll retest still pending.
- Gate: `cargo fmt` clean; unit
  `queued_merge_gate_and_confirmation_follow_v1`
  (paused mismatch, relayed kinds, opens-with /
  interleaved / trailing attachments, truncation,
  settle close/refusal) + Runtime
  `queued_merge_confirms_attachment_order_before_merging`
  (no merge on paused mismatch, plain pair merges
  at once, attachment pair asks first, Cancel,
  confirm busy) — results in the lane report; CI on
  push is the gate of record (clippy + full tests).
