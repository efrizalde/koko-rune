# Round56 projects: CloneProject dialog + `projects.clone.*`

Lane `feat/projects-r56` off origin/main `bf2682a`
(r55 merged; parity 96.4077/96.0904 vs koko `a29d4c6`,
projects 95.67 r54 / 95.84+95.50 r55 audit, requests
96.72+96.46 — sidebar text-AA floor, no paint guess).

## Audit

r55 seeded the three implemented-but-unseeded a29d4c6
surfaces and named what stayed unseeded because
unimplemented: CloneProject dialog + `projects.clone`
wiring, startup recovery screen, update-surface host.
Startup recovery landed in the r55 dialogs lane. Clone
was wholly absent here: no menu row, no dialog, no
`projects.clone.*` call, no feature gate — a projects
behavior gap, not a paint delta, so this lane ports it
whole (v1 judge read as text at `a29d4c6`:
`dialogs/CloneProject.tsx`, `packages/koko-client/src/
projectClone.ts`, `types.ts` ProjectClone/feature,
`groups.ts` cloneProgressLabel, `sidebar/rows.tsx`
AddProjectButton).

## Landed

- Add menu third row "Clone from address…" /
  "Copy a repository onto this machine as a new
  project", painted only when the daemon advertises
  `projects.clone.v1` (v1 `supportsProjectClone`).
- Clone sheet (500 wide, v1 copy/geometry): Repository
  address (mono, placeholder, invalid ring while typed,
  Enter starts), Folder (mono, "Beside your other
  projects", help line), "Only the latest commit"
  checkbox + help, one card per daemon clone (name,
  path, status line), error line, Close / Clone
  ("Starting…" while the start call is out, disabled
  until the address looks like one).
- `looksLikeRepositoryAddress` ported exactly
  (schemes, scp-like, absolute/Windows paths; whitespace,
  leading `-`, `::` refused). `cloneStatusLine` /
  `cloneProgressLabel` wording exact ("Cloning 42% ·
  18 MB · 2.2 MB/s", "Checking out …", "Adding…",
  "Added {name}", problem hint over title).
- Wiring: `projects.clone.list` on open and 1s poll
  while any clone runs (v1 `CLONE_POLL_MS`); start
  sends `{url, shallow?, path?, space_id?}` (v1
  serialization, protocol params builder) (active
  space rides, empty folder omitted) and clears the
  fields on success; cancel/dismiss/retry (retry keeps
  the clone's shallow pick, failed non-shallow also
  offers "Shallow clone"). Every mutation re-reads the
  list before settling (v1 `act()`); a refused mutation
  names itself over the re-read list. Closing/Escape
  leaves a running clone going; reopening re-reads.
  A done clone marks lists dirty daemon-side (v1
  refreshLists on the done transition; poll stops once
  none is cloning). Session end settles an in-flight
  call connection-lost, named. No client names the
  disconnect in the sheet, never a silent queue.
- Seeded `clone-project{,-dark}` scenes (running card
  with progress, failed card with hint + retry/shallow,
  done card) + CI snaps 136 -> 138. Capture targets
  only: no v1 ref exists yet, no Δ8 claimed; seeded
  frames otherwise unchanged, so 96.4077/96.0904 vs
  a29d4c6 stands.

## Deviations / owed

- Error wording is the house "Couldn't {action}: …"
  shape, not v1 `problemSentence` (same deviation as
  the group sheet).
- Menu-row glyph is the local branch icon, not v1's
  `cloneRepository` artwork; dialog has no spoken
  announcer (v1 aria-live status line) — owed with the
  other dialogs' spoken tail.
- No v1 ref frame for the clone sheet: next refs round
  should capture it and add it to the denominator
  explicitly. Update-surface host still owed (other
  lane). Not release-ready: unsigned, no device test.

## Gate

Unit: address check, status lines, `parse_clones`,
frame test (gated menu row, open/list, invalid inert,
start params, settle clears + card paints, 1s poll,
refusal naming), seeded paint assertions. fmt/clippy/
test results in the lane report; CI is the gate of
record under the 12-worker round.
