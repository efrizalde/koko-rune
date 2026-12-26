# Pals groups: list / create / members / chat entry (r38 lane PALS GROUPS)

Base: `origin/main` 28ce2f9. v1 judge: koko `6b5042c`
v0.5.0. Sources read at 6b5042c:
`apps/gpuix/src/pals/{GroupsSection,CreateGroup,groups,Field}.tsx/ts`,
`packages/koko-client/src/palGroups.ts`
(`groupDraftProblems`, `mergeMessages`), kit
`Checkbox`/`RadioRow`/`Field`, nav `Dialog`/`DialogHeader`.

## Audit (before)

- List was live (r37): `pals.groups.list` folded to
  name/members/talking; method-not-found hid the area.
- New group and group-row presses settled as named
  refusals; no create form, no member picker, no
  timeline held, `pals.groups.changed` payload dropped
  (list re-read only, deletions not dropped).

## Ported

- Members fold whole: answering order, active/inactive
  status, `reply_mode`; Pal life status folds too (the
  picker excludes deleting/archived, labels Paused).
- New group dialog (520, v1 `CreateGroupDialog`):
  name field (placeholder "Launch team", submit on
  Enter), member picker (checkbox rows, avatar 20,
  pick order = answering order, six cap dims the
  unpicked, "Create a Pal first." when none listed),
  who-answers radios (`all`/`mentioned`, v1 copy),
  `groupDraftProblems` verbatim ("Add a name", "Keep
  it under 40 characters", "Pick at least one Pal",
  "Pick up to 6 Pals") painted after the first Create
  press, footer error on daemon refusal (dialog stays,
  busy-guarded), Cancel/X close (not while busy).
  Create queues `pals.groups.create {name (trimmed),
  pal_ids (pick order), reply_mode}`; success folds via
  v1 `putGroup` (replace in place / prepend), closes,
  and opens the new group.
- Group chat entry (v1 `openGroup`): row press selects,
  sets `open_group`, clears the Pal selection, queues
  the newest `pals.groups.messages {group_id}` page
  into the held timeline (merged by `seq`, replacement
  wins, `has_more` kept on after-reads, long bursts
  page again), and the owner switches to home with
  settings closed. Offline press refuses named and
  rolls the row selection back. Stale pages for a
  group no longer open drop; a newest/older failure
  notices, an after-read failure stays quiet (v1).
- Feed: `pals.groups.changed` carries its payload —
  deletion drops the group and closes it if open;
  otherwise list re-read plus, for the open group with
  a grown timeline, `pals.groups.messages` after the
  last held `seq`. Any `pals.changed` also re-reads
  groups (v1 groups feed). Reconnect re-reads the open
  timeline's newest page. A list answer without the
  open group closes it.
- Seeded scene `pals-group-create` (+ CI snap) paints
  the dialog over the seeded sidebar.

## Still owed (exact)

- Group chat stage paint + composer
  (`pals.groups.send`/`continue`/`stop`/plan, mentions,
  attachments) — parallel pals-chat lane; this lane
  holds `open_group` + timeline for it.
- Group settings sheet (rename/members update via
  `pals.groups.update`, organizer, keep-talking) and
  the row overflow/right-click menu (Open/Settings/
  Delete… + `pals.groups.delete` confirm) — settings
  lane. Member editing therefore exists only at
  create time here.
- Older-page load trigger (scroll) with the chat
  stage; dialog focus trap/Escape/outside-press and
  exit motion (house dialog precedent); preset
  portraits in picker avatars (initial disc, as r36).
- Parity % vs 6b5042c refs: no Pals-group reference
  frame; seeded scene added, no number claimed. Not
  release-ready: unsigned, no device test.

## Gate

Targeted unit tests (create validation/pick order/
params/refusal/success-open, entry timeline merge/
after-read/stale/deletion, picker cap + name length)
+ fmt + clippy. `CARGO_BUILD_JOBS=1`.
