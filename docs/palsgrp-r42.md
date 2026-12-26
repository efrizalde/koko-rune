# Pals group plan step editing (r42 lane PALS GROUP)

Base: `origin/main` 4f67de0. v1 judge: koko `6b5042c`
v0.5.0. Recorded from v1:
`pals/conversations/PlanCard.tsx` (`LiveSteps`),
`pals/conversations/actions.ts` (`editPlanStep`).

## Audit (before this lane)

Group settings sheet landed r41; group chat depth
still owed (named in `src/pals_group_chat.rs`):
attachments upload, group detail pane, and plan step
editing. `pals.groups.plan.edit` RPC params/outcome
were already complete in `pals_rpc.rs`, but no UI
queued it and its settle fell through unhandled:
plan steps painted read-only, so a proposed plan
could not be corrected before Start.

## Landed

- Plan card steps (v1 `LiveSteps`): an editable step
  (proposed plan, or pending step of a plan not
  done/cancelled) with more than one active loaded
  member paints a who-select chip (`Who does step N`)
  instead of the plain name; press cycles to the next
  active member in member order (kit Select
  precedent, organizer select r41) and queues
  `pals.groups.plan.edit` reassign. A proposed plan
  with more than one step paints a remove button per
  step (`Remove step N`) queueing the remove edit.
- Guards in `plan_edit_step` mirror v1 exactly:
  remove only proposed + a step stays; reassign only
  editable, to a different active loaded member.
- Settle: answered group folds (`putGroup`, v1);
  a refusal notices (v1 toast) and changes nothing.
- Seeded scenes `pals-group-plan` (+dark) and CI
  snaps. No v1 ref frame for the plan card exists in
  the parity set, so no parity % is claimed.
- One test: cycle params, fold, remove, refusal
  notice, same-Pal/non-member/last-step/finished-step
  guards queue nothing.

## Honest deltas / owed

- Who-select cycles on press; v1 opens a dropdown.
  Same values, different pick gesture (r41 precedent).
- Refusal line is the daemon's raw line (local
  precedent); v1 wraps via `toastProblem`
  ("Couldn't remove the step: …" shape).
- Attachments upload + Group Details right-sidebar
  pane still owed (unchanged).
- Not release-ready: unsigned, no device test.
