# Settings r53 — Threads title/stop-silent + Global notes selects

Lane `feat/set-r53`, base `origin/main` `4ac3d56`
(r52 merge, 96.4069). Judge: koko `7d6028d`,
re-verified latest main at lane start (`gh api
repos/efrizalde/koko/commits/main` =
`7d6028db3a54…` = pin, no chase owed), read as
text (`settings/primary.tsx` General,
`koko-client/src/acpIdleLimit.ts`,
`notes/home.ts`, `settings/controls.tsx` Select).
Audit source: `docs/set-r52.md` left tail +
behaviors-left §3, re-verified against code at
`4ac3d56`: shortcut recording/rebind registry,
notification rows, storage factory reset +
reclaim progress/poll, composer-style cards,
material opacity paint, settle rows + popovers
all already real (stale §3 lines). Biggest
remaining named gap: the three v1 General rows
absent entirely — Title agent, Stop silent
agents, Global notes.

## v1 record (7d6028d)

- Threads order: Generate titles, Title agent,
  HelperHealthNotice, Stop silent agents,
  Auto-settle, Archive settled, Tell agents,
  Ask before closing. Title agent options:
  Thread's agent (`''` → wire `title_provider:
  null`) + providers except `acp`, pick writes
  `updateSettings({title_provider})`; searchId
  `title-agent`. Stop silent: `acp_idle_limit`,
  9 choices Agent default/5/10/15/20/30/60
  minutes/2 hours/Off, absent reads
  `provider_default`, Off swaps the description
  to the hang-risk hint; daemon applies it to
  new turns.
- Notes section after Files: Global notes
  Shared across environments / Separate per
  environment, persisted device-locally in
  `notes-preferences.json` `{globalHome}` in the
  config dir (temp + rename, only literal
  `separate` separates); shared routes global
  notes to the local daemon across environment
  windows, switching never moves a note.

## Ported

- `SelectMenu::{TitleAgent, AcpIdleLimit,
  GlobalNotes}` join the r48/r52 popover machine
  (open on selected, clamp, re-press close,
  change-only pick). Title options are Thread's
  agent + the seeded rail kinds (same seam as
  Default agent; live `providers.list` options
  owed with that row), wire `title_provider`
  kind or null; an unknown saved kind paints
  verbatim on the trigger and a Thread's-agent
  pick still clears it. Stop-silent patches
  `acp_idle_limit` (known choices only) with
  v1's two hints. Both ride `settings.update`
  through the held document + outbox; daemon
  effect is real (title/recap generation,
  idle watchdog on new turns).
- Global notes row + Notes section after Files;
  pick writes `notes-preferences.json` beside
  `device-prefs.json` (temp + rename) and reads
  back on load. Shared-home routing across
  environments owed: this build has the one
  bundled daemon, so the stored choice is real
  but has no second environment to route yet.
- Popover anchors frame-tested with/without the
  settle rows and both stop-silent hint heights
  (row pitch by description lines); seeded scene
  `settings-general-threads-select` (title-agent
  popover open) for visual judging. No v1 ref
  frame for the open state, no parity number
  claimed; the always-painted rows shift the
  General pane below Threads as in v1.
- Search entry `title-agent` lands on General.
- Tests: `threads_and_notes_selects_pick_patch_
  and_persist` (doc read defaults, change-only
  wire patches incl. null clear, unknown kind,
  notes file write/read-back),
  `threads_notes_select_popovers_align_over_
  triggers` (frame alignment, settle on/off,
  both hint heights).

## Left (named, not hidden)

- HelperHealthNotice, Source control (writing
  style), Preview folders rows/sections in
  General; live provider options + provider
  marks in the title/default-agent popovers.
- Remaining cycle-on-press selects (Projects,
  schedules, pairing, compaction, quiet hours,
  max agents, rest of settings); popover
  outside-press/type-ahead/fade/focus-return.
- Icon-set artwork, hardcoded reads, OS
  translucency substrate, theme cross-fade/
  macOS poll, global-notes cross-environment
  routing: unchanged.
- Not release-ready: unsigned, no device test.

## Gate

- `cargo fmt` clean; targeted tests + CI run id
  in the lane report; CI is the full gate (fmt +
  clippy `-D warnings` + test + no-JS/Python +
  snaps). Local disk quota forced the shared
  `CARGO_TARGET_DIR` of the main checkout.
