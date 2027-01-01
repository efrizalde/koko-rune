# Settings r76 — Questions longest-wait select

Lane `feat/r76-settings`, base `a44d9e3`
(judge koko `4dcaca7` v0.5.8 = pin). Owed items
from `docs/settings-r75.md`: the MCP section
(needs the daemon-lane `providers.list` catalog
decode), tabular digits / FieldShell click-to-
focus, arrow-key row focus and friends. This
lane closes a different real gap found against
the judge: Behavior > Questions painted only
the deadline switch; v1's second row was absent
entirely, so `ask_deadlines.max_seconds` could
not be read or changed in the port at all.

## Comparison (v1 judge)

- v1 `apps/gpuix/src/settings/primary.tsx` at
  `4dcaca7` `AskDeadlineSection`: switch row plus
  "Longest wait an agent can set" / "Shorter
  requests keep their own time." with a
  non-compact `Select` (`settings-ask-deadline-max`,
  min-width 144), `disabled={!deadlines.enabled}`,
  writing `{...deadlines, max_seconds}`.
- v1 `packages/koko-client/src/requestCards.ts`:
  `ASK_DEADLINE_DEFAULTS` enabled / 900;
  `askDeadlineOptions` choices 300/600/900/1800/
  3600/14400 labelled "5/10/15/30 minutes",
  "1 hour", "4 hours"; a wait set elsewhere is
  sorted in and labelled by `waitText`
  ("45 s", "10 min", "1 h 30 min").
- v1 `kit/SelectTrigger.tsx` + `kit/controls.ts`:
  disabled trigger is `ink(0.035)` fill with
  tertiary label/chevron, no hover or press.
- The port read only `ask_deadlines.enabled`;
  `max_seconds` was preserved as a sibling on
  toggle but never surfaced.

## Ported

- State `ask_deadline_max: u64` (900 default) in
  `src/settings.rs`, read in `apply_doc` from
  `/ask_deadlines/max_seconds`.
- `ask_deadline_choices` / `wait_text` carry the
  v1 option list, custom-wait insertion, and
  labels; `SelectMenu::AskDeadlineMax` is a
  dynamic popover anchored after the Questions
  section (centre `-(30 + 39.7)`), 144 trigger,
  190 popover like the other non-compact selects.
- Pick writes `ask_deadline_max=<seconds>`;
  `apply_patch_to_doc` merges it into the
  `ask_deadlines` object keeping `enabled`, and
  starts from the v1 defaults when the object is
  absent. Same-value pick writes nothing.
- Disabled state paints `select_disabled`
  (ink 0.035 fill, tertiary label/chevron, no
  press/focus) while deadlines are off.
- Test `ask_deadline_max_choices_pick_and_patch`
  pins labels, custom-wait sort + `waitText`,
  doc read, same-value no-patch, pick patch with
  sibling kept, and absent-object defaults.

## Left (named, not hidden)

- The `Tools the Coordinator may use` MCP
  section, as r75 left it: needs the daemon-lane
  `providers.list` catalog decode
  (`coordinator_mcp_servers`) first.
- Tabular digits are not forced; a click on the
  Delegation field's padding/unit does not focus
  the input (v1 FieldShell `onClick`).
- Arrow-key row focus, landed-row anchor, accent
  folding, cycle-on-press selects (schedule
  editor, pairing expiry) — as r75 left them.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` on `src/settings.rs`; CI is the
  full gate (fmt + clippy `-D warnings` + test +
  snaps). Local targeted test outcome recorded
  in the lane report; 12-lane load makes local
  builds unreliable.
