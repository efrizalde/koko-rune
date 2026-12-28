# federation r56 — MachinesFooter

Base `origin/main` bf2682a (r55 merged). Judge v1
a29d4c6 read as text: `sidebar/MachineFilter.tsx`
(`MachinesFooter`), `machines/format.ts`
(`footerText`) + `format.test.ts`, `sidebar/marks.tsx`
(geometry), `Sidebar.tsx` placement,
`packages/koko-client/src/types.ts`
(`NetworkStatus.outbox: OutboxSummary`).

## Audit (candidates vs tree at bf2682a)

- Merged lists: per-machine fetch+cache r52, merged
  tasks r53, update-run r55. Merged notes still owed
  (toggle lives on unported Notes page), remote
  thread open still a named refusal.
- MachinesFooter: absent whole — no sidebar footer,
  and `network.status.outbox.queued` was dropped at
  parse. **This lane.**
- Glyph persistence/tooltip, SSH bootstrap,
  daemon-computed borrow offers: still owed.

## Slice

- `machines_rpc::machines_footer_text` ports v1
  `footerText` rule for rule: "4 machines · 1
  offline · 1 paused", plus "· 2 waiting" while the
  outbox holds work; paused is never "offline".
  Rows here are all network members, so v1's
  saved-only (`member: false`) offline exclusion
  has no row to exclude (named deviation: saved-only
  machines are not modelled in the member list).
- `NetworkStatus.outbox_queued` parses
  `outbox.queued` (absent = 0, v1 `?? 0`), folded
  into rest on every status fold (answer or
  `network.changed` push).
- Paint (v1 geometry): sidebar bottom, only once a
  live status names 2+ machines; h28, mx6, mb6,
  pl8/pr8, radius 8, gap 4, 16px mark slot with 6px
  dot (warn #e8a317 while any unpaused machine is
  offline, else good #00bc7d), label 12px muted
  0.72 truncated, hover wash, press opens Settings
  → Machines (`open_machines`, re-reads status).
  Offline reads the presence word only, same as the
  update-run fold.
- Seeded `machines-footer{,-dark}` scenes (4
  machines, 1 offline, 1 paused, 2 waiting — v1's
  own example counts) + CI snaps. No v1 ref frame
  for the footer, no Δ8 claimed; other seeded
  scenes unchanged (no live status, no footer).

Owed: merged notes, remote thread open/routing,
glyph persistence/tooltip, ts_name tooltip, SSH
bootstrap legs, daemon-computed borrow offers +
answers, saved-only member rows, second-machine
device verification (zero — footer counts against a
real second machine untestable here).
Not release-ready: unsigned, no device test.

Tests: v1 `format.test.ts` footer cases mirrored
in `machines_footer_text_counts_match_v1` (+ outbox
parse/absent); `machines_footer_paints_live_counts_
and_opens_machines` (absent without live status,
paints seeded, press opens Machines tab).
