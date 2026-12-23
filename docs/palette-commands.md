# Palette intent commands — real

Record (rust-anything): v1 source (`efrizalde/koko` b482d8f)
was not on disk in this lane, so behaviour was recorded from
the sources that judge it here: `src/rest.rs` header +
`docs/r1-sidebar-audit.md` (v1 sidebar anatomy: unread
envelope glyph priority, space name in the section row,
mark-all-read tool, bell attention kinds) and koko-v2's
v1-judged core (`sidebar/attention.rs`: blocked > failed >
done/unread, next-attention cycling, mark-unread signals;
`projects/org.rs`: settle is `threads.update {settle:true}`
with running/waiting/archived/coordinator/already refusals;
`shell_ui`: split mirrors the open thread into a second
pane, go-back selects the previous thread, new-space name
entry commits `spaces.create {name}`, spaces fold from
`spaces.list` sorted by position).

## Landed (feat/palette-commands-real)

- **Split right** (Ctrl+\\): real second pane. `Rest.panes`
  holds two flat thread indices; the active pane is the main
  content/composer, the inactive pane paints its cached
  turns read-only with a header (press focuses it, swapping
  transcripts; X closes the split). Picking a sidebar thread
  loads the active pane; picking the inactive pane's thread
  focuses it. Cap is two panes (v1 splits further).
- **Go back** (Alt+←, titlebar back arrow): back stack of
  opened threads/pages (selection, Tasks, Settings,
  Schedules, new-chat), recorded on every surface change,
  popped by the command; empty stack is a no-op.
- **Mark thread unread** (Ctrl+Shift+U): local unread signal
  on the thread; sidebar row paints the v1 envelope glyph
  (priority pending > working > failed > unread > pinned)
  and a 600 title; selecting the thread or mark-all-read
  (section tool, now wired) clears it. Survives list
  refresh by thread id. Not persisted across restarts and
  not a daemon field (v1 keeps it client-side too).
- **Next thread needing attention** (Ctrl+Shift+A): v1
  order blocked (pending) > failed > unread, cycling after
  the current thread in that list and wrapping; settled and
  running threads never ask. Within a rank, sidebar order
  (no `updated_at` in the local row yet — v1 sorts newest
  first within rank).
- **Settle thread**: live sends `threads.update
  {thread_id, settle:true}` through the daemon client
  (optimistic settled flag, rollback + notice on RPC error
  or connection loss, list refresh folds `older_at`);
  seeded/no-client settles locally. Running/waiting/already
  settled refuse with the reason named. Settled rows dim in
  the sidebar and group under Settled in Activity view
  (Working section also real now: `running` status folds).
- **Copy link or path of this surface** (Ctrl+Shift+C):
  real clipboard write via Rune `Tx::copy_then` at the
  pinned rev (palette press, Enter, and chord all carry the
  `Tx`); outcome named in a notice pill. Payload: open dock
  file path, else a `koko://` link naming the surface
  (thread/tasks/settings/schedules/new-chat). The exact v1
  link spelling is not in the recorded sources — verify
  against v1 before claiming link parity.
- **New space…**: name-entry dialog (palette + rail plus);
  live commits `spaces.create {name}` busy-until-settle
  with inline errors, dialog open refreshes `spaces.list`;
  seeded appends locally. The space appears as a rail
  initial button (press toggles active) and its name follows
  the sidebar section label. Project filtering by space is
  not applied: `ProjectRow` carries no `space_id` yet.

Seeded palette scene is unchanged (no spaces/unread/panes/
notice seeded): Δ8 whole-frame vs b482d8f refs 92.07 light /
93.21 dark (recorded 92.04/93.15), judged visually side by
side — no regression. No placeholder UI: every command changes real
state, sends a real RPC, or names its refusal.
