# fed r46 — member names ("Name your machines")

Base `origin/main` 09a1116 (r45 merge). Judge re-verified:
koko main still `7d6028d`, read as text via `gh api`
(`settings/Machines.tsx` `NameYourMachines`,
`settings/machinesModel.ts` `unnamedMachines`,
`packages/koko-client/src/forkMachine.ts`
`shortMachineName`/`looksGeneratedName`,
`machines/notice.ts` dismissal file).

Audit of the owed list at base: doctor/outbox/
follow-updates/remove landed (r36/r34/r45);
clipboard-auto + Get Tailscale opener landed (r41,
`open_url_pending` to tailscale.com/download);
per-machine connections/merged lists still owed whole
(single-daemon tags stay local/none-recorded); borrow
opener still owed (`open_account_queue` dead-code,
queue engine tested); update-all absent (no
`network.update_all`, no per-machine update rows —
`updateRun.ts` model whole owed); SSH-add absent (no
environment dialog). Member names was the smallest
complete slice: the hint was absent whole and member
names painted raw (`.local`/tailnet suffixes kept).

Landed:
- `machines_rpc::short_machine_name` +
  `looks_generated_name`, ported rule-for-rule
  (suffix strip incl. `*.ts.net`; all-digits, hex+digit,
  generated prefix, `ubuntu-s-` family, 5+ digit run).
  `parse_status` folds member names short (v1
  `buildCards`: `shortMachineName(name) || name`), so
  cards, sidebar filter label and menu all read the
  short name.
- "Name your machines" section at the top of
  Settings > Machines, live + network-on only (v1
  paints it above the Machines list, never on the
  network-off branch; seeded card unchanged): v1 copy
  (singular/plural), "Not now" (`machines-names-dismiss`),
  one row per generated-name member (`name-hint-{id}`:
  icon, current name w150, field
  `name-hint-input-{id}` placeholder "For example,
  Studio PC", Rename `name-hint-save-{id}` disabled
  while blank/busy). Enter submits (v1 `onSubmit`).
- Save queues the existing `network.rename` (trimmed,
  blank no-op), busy named per row, single-flight drop
  leaves no busy mark, refusal settles on the pane
  problem (v1 toast; no toast surface here), fresh
  status renames the card and the row leaves the hint.
- Dismissal persists in `machine-names-hint.json`
  (`{dismissed: true}`) in the own KokoRune root,
  loaded live only at startup (v1 config-dir file;
  seeded/tests write nothing). A failed write keeps
  the choice this run and names itself (v1 silently
  re-shows next time).

Deviations: badge is the card laptop/server icon (no
per-machine glyph model — federation owed); section
shell is the house card, not v1 `Section` chrome;
`friendlyMachineName` (Tailscale-name substitution)
not ported — `ts_name` is not parsed yet, so a
generated name with a friendly tailnet name still
shows generated and is offered for renaming.

Tests: machines_rpc v1 name cases + parse fold; rest
hint filter order, blank/trim/busy/single-flight/
refusal settle, dismissal persist + reload.

Still owed (federation): per-machine connections +
merged threads/projects/tasks lists (+ tags/footer/
remote glyphs), borrow opener UI, update-all
(`network.update_all` + update-run rows/retry),
SSH-add environment dialog, terminal Paste from…,
`ts_name`/friendly names, second-machine device
verification (zero). Not release-ready: unsigned, no
device test.
