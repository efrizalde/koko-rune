# fed r45 — remove-machine dialog (stolen + also_remove)

Base `origin/main` cf8b560 (r44 merge). Owed slice from
docs/machines-rpc.md / behaviors §10: remove "stolen"
variant + `also_remove` list. Recorded vs koko `7d6028d`
`settings/Machines.tsx` `RemoveDialog` + `types.ts`
`NetworkRemoveParams {machine_id, stolen?, also_remove?:
MachineId[]}`.

Was wrong, not just missing: the wire sent
`also_remove: true` (a bool where v1's type is a member
id list), the confirm desc was the stolen hint, and the
dialog closed before the settle with failures landing
on the pane problem.

Landed:
- `MachineAction::Remove {machine_id, stolen,
  also_remove}`; params exactly v1's shape.
- `Dialog::RemoveMachine` (the generic Confirm
  `drop_machine` arm deleted): title `Remove {name}?`,
  desc "{name} leaves your network on every machine.
  Its projects and threads stay on it.", field "If it
  is lost or stolen" + checkbox "This machine might be
  lost or stolen" + hint "Every machine then drops the
  keys and device tokens it gave it.", field "Also
  remove machines it added" with a checkbox per other
  member (v1 lists every other member card, self
  included), destructive confirm "Remove from
  network", testId keys `machine-remove-stolen` /
  `machine-remove-also-{id}` / `machine-remove-confirm`
  / `machine-remove-error`.
- Confirm (`confirm_remove_machine`): ticked ids
  re-ordered to member order, target/stale ids dropped
  (v1 filters `others` by its tick map); single-flight
  guard drops a twin press; live dialog stays open
  busy ("Removing…"), refusal names itself inside the
  dialog and keeps the list, success folds the fresh
  status and closes; seeded/offline rows (target +
  also-remove) drop locally and it closes at once.

Deviation: v1's non-member arm ("Forget machine",
legacy profile + SSH tunnel stop) has no surface here —
every row this client lists is a network member, so
only the member arm exists. Dialog shell stays the
shared 512 card (v1 480).

Tests: machines_rpc wire shape (stolen + id list),
rest confirm ordering/stale-drop/busy/refusal-in-dialog/
retry-settle/seeded-drop, fake-daemon `network.remove`
frame with exact params.

Still owed (federation): per-machine connections +
merged threads/projects/tasks lists, MachinesFooter,
remote glyphs, unified accounts/offers borrow opener,
update-all (+ update-run phases/retry), SSH-add
environment dialog, terminal Paste from…, What is
this? intro, `outbox.changed`/`network.changed` push,
signed well-known proof on direct routes, second-
machine device verification (zero).
