# Composer r79: paste announcer suspends unmounted

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r78.md` remaining list ("The
announcer ticks with the open draft even under an
overlay, where v1 unmounts it with the composer")
and v1 source at the pin (`PasteNoticeAnnouncer`
mounts inside `Composer`; its claim/deliver/finish
timers are effect cleanup on unmount). No seeded
frame carries paste state, so parity frames bound
the surface, not this slice; the announcer is
zero-size, so pill geometry is unchanged.

## Fixed

- **Replacing surfaces suspend the queue**:
  `composer_mounted` mirrors `view`/`content` —
  settings, schedules, Tasks/Usage, a group stage,
  or a connection phase (connecting/unavailable/
  pairing/startup failure) replaces the card and
  unmounts the composer, so the announcer now
  suspends instead of ticking lines nobody can
  hear, and the poll stands down until remount.
  Popovers over the card (palette, dialogs, menus)
  leave it mounted and ticking, as in v1.
- **Suspend is v1's unmount cleanup**
  (`PasteSpokenQueue::suspend`): a delivered line
  is dropped with the shown text (never repeated
  on return), a claimed-but-undelivered line is
  handed back unclaimed so the remounted announcer
  re-claims it (clear, +50ms) instead of landing
  it at once after a long overlay, and other
  drafts' queued lines are untouched.

## Verification

Tests `paste_spoken_queue_suspends_when_announcer_unmounts`
(`src/pasted_text.rs`: undelivered re-claim,
delivered dropped, other draft untouched, idle
no-op) and `composer_mounted_gates_on_replacing_surfaces`
(`src/main.rs`), both green in CI run
53097680780, whose `cargo fmt --check` and
`cargo clippy --workspace --all-targets --
-D warnings` also passed; `ohmyrust audit` 0
errors. That run's full test step failed 14
tests in untouched areas (daemon, dock, settings,
terminal, transcript, and pre-r79 composer tests
whose paths this lane does not touch); local
targeted compile did not finish on the shared
CPU (12 lanes) and was stopped once CI had
proved the new tests. Parity vs `4dcaca7` refs
not measured in this lane; no parity number
claimed.

## Remaining (exact)

- `@pastedN` inline token chip itself (token
  position on restore, a duplicate paste after the
  upload already landed, sending the attachment at
  its paste position), read-only
  `AttachmentTextPreview`, branch notice: unchanged
  from r78's remaining list.
- A pasted-text chip restored or borrowed with
  no local text cannot be matched for the
  duplicate check: unchanged from r78.
- Shift-paste through the stray-typing redirect
  and rich-link restore for a plain paste:
  unchanged from r78.
- Factory-reset and startup-failure exits call
  `process::exit` directly and bypass `on_quit`;
  any hold then rides the daemon lease. A quit
  whose unlocks cannot land inside the 2s grace
  likewise falls back to the lease, as in v1.
