# Behavior lane r39 — settle settings daemon writes

Base `aa1a9a0` (origin/main), v1 judge `efrizalde/koko`
`6b5042c` (v0.5.0). Audit source: behaviors-left audit
2026-12-26 vs `6b5042c` (r36) §3 — "settle rows missing:
`archive_settled_after` (never/7/30/90), per-project
`older_after`, `clean_on_settle` + settings-search
controls; unknown-key preservation on settings save must
stay audited". Re-verified at `aa1a9a0`: no `older_after` /
`archive_settled_after` anywhere in `src/`; the General >
Threads section painted only titles / tell-agents /
ask-before-closing, so a live daemon's settle policy was
unreadable and unchangeable from rune (the daemon still
applied its own defaults invisibly).

Picked over the other intent-only candidates at `aa1a9a0`:
tasks batch send (`tasks.items.send_batch`) has no
selection set or batch composer at all in rune yet — a
surface build, not one write; Machines Tailscale /
What-is-this and onboarding style picks record intents but
are URL-open / device-local appearance, not daemon
writes; Send test notification patches a local record
only (OS post, no daemon field). The settle selects are
the highest-value real daemon write that lands whole.

## v1 record (6b5042c)

- `apps/gpuix/src/settings/primary.tsx` General > Threads,
  in order: Generate thread titles, Title agent, helper
  notice, Stop silent agents, then the two settle rows,
  then Tell agents about Koko, Ask before closing.
- Auto-settle inactive threads paints only when
  `s.older_after !== undefined`; description "Threads
  without a new turn settle into the Settled group.
  Pinned, working, waiting and unread threads stay
  active."; change = `updateSettings({ older_after })`.
- Archive settled threads likewise gated on
  `s.archive_settled_after !== undefined`; description
  "Settled threads archive after this long. Snoozed,
  failed and schedule threads stay settled. Archived
  threads can be brought back."; change =
  `updateSettings({ archive_settled_after })`.
- Choices (`packages/koko-client/src/older.ts`):
  `OLDER_AFTER_CHOICES` never / thirty_minutes / two_hours
  / one_day / three_days / seven_days / thirty_days with
  labels Never, 30 minutes, 2 hours, 1 day, 3 days, 7
  days, 30 days; default when null/absent `seven_days`.
  `ARCHIVE_SETTLED_AFTER_CHOICES` never / seven_days /
  thirty_days / ninety_days, labels Never, After 7/30/90
  days settled; default `never`.

## Landed (feat/behav-r39)

- `Settings.older_after` / `archive_settled_after`:
  `Option<String>`, `None` = field absent from the daemon
  document (row hidden, v1 `!== undefined`; seeded scenes
  and older daemons paint exactly as before, no parity
  change claimed). `apply_doc` adopts present values,
  present-but-null or unknown reads as the daemon default.
- Rows paint in v1 relative order (after Generate thread
  titles, before Tell agents; title-agent / helper /
  stop-silent rows still owed between them) with v1
  titles, descriptions, choice labels, and testIds
  (`settings-older-after`, `settings-archive-settled-after`
  as element keys). Press cycles choices — the repo-wide
  select substitute; the popover menu stays owed.
- A pick patches the held settings document at the
  top-level wire field (known choices only) and queues
  `Out::SettingsDoc`, so the write rides the existing
  `settings.update` outbox drain; unknown sibling keys in
  the document survive (whole-doc write, asserted).

## Still owed (audit §2/§3, re-verified at aa1a9a0)

- Per-project `older_after` override + `clean_on_settle`
  (v1 settings/Projects.tsx cleanup switch), settings-
  search entries for the settle rows (`auto-settle`,
  `archive-settled` searchIds), select popover menus.
- Intent-only presses: Machines Get Tailscale / What is
  this?, onboarding style picks (backdrop/icon/composer/
  density/diff), diff display sliders empty closure, Send
  test notification (no OS post), account Default-for-
  provider / Projects Choose… / Compact idle patch-only,
  group-project Change… folder panel.
- Tasks batch send-to-agent (no selection set yet),
  archive unarchive Undo toast, F2 rename entry.

## Gate

Unit test `settle_rows_follow_daemon_field_presence_and_write`
(absent = hidden, present/null defaults, pick writes wire
value + queues outbox + unknown keys preserved, unknown
choice never writes). fmt + clippy `--all-targets
-D warnings` + workspace tests + ohmyrust audit.
