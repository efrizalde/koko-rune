# Pals Group Details pane (r47 lane PALS behavior)

Base: `origin/main` 1b48e1e. v1 judge: koko
`7d6028d`. Recorded from v1 as text:
`apps/gpuix/src/pals/GroupChat.tsx`
(`GroupDetailPane`/`DetailCard`, ~110 lines).

## Audit (what was actually left)

Port-map Pals rows r36–r46 + behaviors-left §1
(stale, verified against code): group settings
sheet (r41), preset portraits (r41), uploaded
avatars (r42), chat apps + channels subscription
(r46) all landed. Still owed: drag reorder of Pal
cards, Group Details pane, Pals onboarding flow,
memory feed/popover depth. This lane takes Group
Details: the floating header cluster and the title
"Toggle Group details" button already toggled the
dock, but the dock painted the coding thread dock —
a wrong surface, not just a missing one.

## Landed

- `pals_group_chat::detail_pane` is the dock
  content while a group chat is open (v1
  `GroupDetailPane` replacing the coding Dock),
  ahead of the Pal detail / thread dock in
  `view()`. Header "Group details" + close
  (`group-detail-close`, shuts the dock), scrolling
  body of three settings cards at dock width.
- Identity card: stacked member avatars (36),
  group name, "{active} of {total} active", and
  the primary block "Edit group settings…" button
  opening the real settings sheet
  (`open_group_settings`, saves via
  `pals.groups.update`).
- Members card: every member in answering order —
  avatar (26), name (12.5/500), "Organizer" line
  under the organizer, Active (v1 green
  `#16a34a`/`#40c977`) / Muted at the right. A
  loaded Pal's row is a button opening that Pal
  (`Intent::OpenPal` → `pals.open`); a member no
  longer on the roster paints "A Pal who left"
  with a blank avatar slot and no press, v1
  exactly.
- Rules card: "Who answers" (Every Pal answers /
  Only @mentioned), "First answers" (All at once,
  then in turns / One at a time), and the trimmed
  group instructions under a hairline when set.
- Seeded `pals-group-detail{,-dark}` scenes (group
  chat + dock open) for CI snaps. No v1 ref frame
  for the pane exists in the parity set, so no
  parity % is claimed.

## Honest deltas / owed

- Card paint is the local settings-card token, not
  v1's glass `settingsCardStyle` + `GlassEdge`
  (same delta as the Pal settings cards).
- Member rows press on click; v1 also takes
  Enter/Space when focused (no focus model for
  rows here yet, hero-chip precedent).
- Drag reorder, Pals onboarding flow, memory
  feed/popover still owed (unchanged).
- Not release-ready: unsigned, no device test.

## Gates

fmt clean local; ohmyrust audit 0 errors / 98
warnings (normalized 96; touched files carry only
their pre-existing large-file/clone-density
warnings). Local test/clippy memory-starved under
the swarm, CI is the gate stated plainly: linux
success at `1f433dd` (run 52043072356,
fmt/clippy `-D warnings`/test/snaps), after two
recorded fixes (unknown group modes take v1's
default label arm; frame-test init/press order).
The two detail snap lines join CI after that run;
seeded snap eye-check is in the lane report.
Windows job still in progress at report.
