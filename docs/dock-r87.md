# Round 87 dock: Artifacts pane spoken announcer

Lane `feat/r87-dock`, base `d63e6eb`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: v1 source at
`4dcaca7` read as text via gh api
(`apps/gpuix/src/dock/Artifacts.tsx` `ArtifactsPane`,
`apps/gpuix/src/dock/artifactsSpoken.ts`); the port's
`spoken::artifacts_spoken` already mirrored the pure
function and its cases, but nothing painted it — the
`spoken.rs` header named it among the tested-unwired
lines. Re-verified on current main: `artifacts_pane`
painted no announcer.

## Gap

v1 paints `artifacts-announcer` (role status,
aria-live polite, 1x1 absolute) carrying
`artifactsSpoken(loaded, listBusy, entries.length,
before !== null, !!error, emptyText)`: silent until
the first list settles, silent beside the Working row
and a failed load with no rows, "Loading artifacts."
while a refresh or Load-earlier runs over shown rows,
then the shown count (with the earlier-available tail
while a cursor remains) so refresh and Load earlier
re-announce. The port painted no live region in the
Artifacts pane, so a screen reader heard none of it.

## Landed

- `src/dock.rs`: `artifacts_announcer_line` maps dock
  state onto v1's inputs — `loaded` settles on failure
  too, `loading` is the list fetch or Load-earlier
  (`artifacts_busy`), never a publish, `shown` is the
  listed rows, `earlier` is the `artifacts_next`
  cursor, `failed` covers the list error and the
  older/publish error slot. Seeded scenes speak their
  two painted cards (notes-pane precedent).
- `src/dock.rs`: the pane paints
  `announcer("artifacts-announcer", ...)` first, the
  zero-size absolute polite status the other dock
  announcers ride, so seeded geometry is unchanged.
- `src/dock.rs`: the painted empty line and the spoken
  `empty_text` share `ARTIFACTS_EMPTY_TEXT` so they
  cannot drift. The dock holds no provider, so both
  keep v1's claude-code wording for every thread, as
  the painted line already did.
- `src/spoken.rs`: header now names the artifacts
  announcer as wired.
- Test: `artifacts_announcer_line_follows_v1_states`
  (pre-load silence, failed-first-load silence, empty
  line, count + earlier tail, Load-earlier and refresh
  Loading, seeded count).

Seeded scenes gain only a zero-size announcer, so no
parity number vs `4dcaca7` is claimed from this lane.

## Owed still (named, not started)

- Tooltip align-start (v1 `Tip align="start"`): Rune
  `help` exposes side only at the pinned rev.
- Send-to row with its sendTo icon (needs the
  machines list and `files.send` in the dock; v1
  renders nothing with a single machine), and the
  remote-file download before open/reveal/copy with
  the remote menus.
- A real multi-language syntax document (v1 parses
  per language on a worker; the port's `highlight` is
  the Rust-shaped tiny tint).
- Remote-machine guard on the open-in chord/menu
  group (the port's dock reads the local project, so
  no remote absolute path reaches it yet).
- The PDF preview itself.
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Tab menu Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, group label in the
  files header (needs the group/member total the
  dock lacks; changed repos alone would misstate
  "2 of 3 repos" as "2 repos").

Gate: `cargo fmt` clean on the touched files;
targeted test result in the lane report. CI on push
is the full compile/clippy/test gate; no CI-green
claim here. Not release-ready: unsigned, no device
test.
