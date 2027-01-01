# Composer r74: window-close `releaseAll`

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r73.md` remaining list
("window-close `releaseAll`") and v1 source at
the pin (`composer/store.ts`: `process.on(
'beforeExit', () => queuedEditHolds.releaseAll())`,
`composer/queuedEditHold.ts` `releaseAll`). The
r67 note "no Rune exit hook wired" is stale: the
pinned Rune (`8ed148e`) has `App::on_quit` and
`App::on_quit_cleanup`, so this slice wires them.
No seeded frame carries a queued-edit hold, so
parity frames bound the surface, not this slice.

## Fixed

- **Closing the window releases every hold**:
  `on_quit` (last-window close, Cmd-Q, Dock quit,
  session end) releases all queued-edit holds and
  resends pending unlocks at once instead of at
  their 15s retry beat, then drains the features
  outbox immediately in order — a save queued in
  the same frame still lands before its unlock —
  instead of waiting for a poll that may never
  come. The poll drain is now the same
  `drain_features_outbox` helper.
- **Bounded grace so unlocks actually land**: v1
  fires the unlock RPCs on `beforeExit` and hopes;
  Rune's `on_quit_cleanup` (2s) holds the process
  open until the hold machine is quiescent —
  nothing held, settling, pending, or in flight,
  including a lock still landing at quit, whose
  confirm queues its unlock during the grace —
  then finishes. No holds owed finishes at once,
  so an ordinary quit is not delayed. Offline or
  a dead client abandons the wait immediately;
  the 600s daemon lease is the backstop, as in v1
  when the process cannot finish the unlock.
- Session end skips the cleanup grace (Rune), but
  `on_quit` still fires the unlocks synchronously
  first, matching v1's best-effort `beforeExit`.

## Verification

Tests `quit_flush_releases_every_hold_and_resends_pending_unlocks`
(`src/queued_edit_hold.rs`: confirmed, settling,
and pending-unlock holds through the flush to
quiescent) and `quitting_releases_every_queued_edit_hold`
(`src/main.rs`: unlock sent at once with its
receipt, grace signal held while settling/in
flight and raised on the last answer, offline
quit does not wait, no holds owes nothing).
`cargo fmt` applied, touching only the three
lane files. `ohmyrust audit`: the tree's one
error is pre-existing (`src/settings.rs`
`PROD_UNWRAP`); this lane adds no error. Local
compile/clippy/test not run: this worktree has
no `target/`, and a cold check on the shared
1.5 CPU / ~1.5 GB free would starve the other
lanes, so compile/clippy/test are CI's gate, not
claimed locally. Parity vs `4dcaca7` refs not
measured in this lane; no parity number claimed.

## Remaining (exact)

- `@pastedN` inline token chip (a duplicate
  paste consumed while the first upload later
  fails restores the text once, not once per
  token as v1's `restorePastedText` does),
  read-only `AttachmentTextPreview`, branch
  notice: unchanged from r73's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r73.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r73.
- A converted paste parked in another draft
  whose upload fails still does not restore
  (r70 limit), so it speaks no restored line;
  the announcer ticks with the open draft even
  under an overlay, where v1 unmounts it with
  the composer: unchanged from r73.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
