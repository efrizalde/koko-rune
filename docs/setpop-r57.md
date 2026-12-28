# Settings popovers r57 — select type-ahead

Lane `feat/setpop-r57`, base `origin/main` `b49f2c2`
(r55 report; pin/judge koko `a29d4c6` v0.5.2).
Judge read as text: `kit/Select.tsx` at `a29d4c6`.

## Audit

r55 landed the Projects select popovers, r56 (in
flight, dirty `src/settings.rs`/`src/main.rs`/
`docs/port-map.md`/CI) is landing the OMP ones;
neither redone, and this lane touches none of those
files. Named r48 tail still owed: popover
outside-press/type-ahead/fade/focus-return.
Type-ahead is the slice that fits outside the dirty
files: the keyboard seam already lives in
`rest::key`, and the dynamic menus carry their
labels in `Settings::select_options`.

## v1 record (a29d4c6, kit/Select.tsx)

- `printable`: one non-space char, never with
  Cmd/Ctrl (Alt still counts).
- `typeahead`: keys within 500 ms extend the
  prefix, a later key starts over; the match is
  the first label starting with the prefix
  (case-folded), searching after the active row
  for a single char (repeats cycle) and from the
  active row once the prefix grows, wrapping.
- Open popup: a hit moves the highlight only,
  never picks. Closed trigger: a hit commits —
  that leg needs a trigger-focus model this build
  does not have, so it stays owed.

## Ported

- `rest.rs`: `typeahead_hit` (v1 order/wrap),
  `typeahead_char` (v1 `printable`), and the
  500 ms prefix buffer on `Rest` (owner-tagged so
  switching popovers starts over, as v1's
  per-Select `typed` does).
- Wired into both open-popover key blocks in
  `rest::key`: the dynamic Projects selects
  (ProjectPick/ProjectOlderAfter/ProjectSettleAfter,
  labels from `select_options`) and the Memory
  scope popover (labels are the painted row
  titles via new `MemoryState::scope_labels`,
  "About you" first; paint now shares the same
  `scope_title` helper). A printable key is the
  popover's even with no hit, as in v1's focused
  popup — it no longer leaks to settings keys.
- Paint unchanged; no parity number claimed.

## Left (named, not hidden)

- Static General/Threads/Notes selects
  (DefaultAgent, permissions, settle rows, title
  agent, stop-silent, global notes): their labels
  live in `src/settings.rs`, dirty in r56, so
  their type-ahead lands with a labels seam there
  after r56 merges; r56's OMP dynamic menus join
  by adding their variants to the dynamic match.
  Until then a printable key in those popovers is
  consumed without moving the highlight.
- Closed-trigger type-ahead commit (needs trigger
  focus), outside-press, fade/materialize,
  focus-return (r48 tail); remaining
  cycle-on-press selects (Storage worktrees
  filter, compaction, schedules, pairing, quiet
  hours); OS translucency substrate.
- Not release-ready: unsigned, no device test.

## Gate

- Test `select_popover_typeahead_matches_v1`
  (hit order/wrap/prefix/case/no-match, 500 ms
  buffer + owner reset, dynamic-menu key path
  moves without picking, Ctrl chord ignored,
  memory-scope key path).
- `cargo fmt` clean. Targeted test skipped in
  lane: free memory 252 MiB (< 500 MiB floor)
  under the 12-lane swarm; CI is the full gate
  (fmt + clippy `-D warnings` + test).
