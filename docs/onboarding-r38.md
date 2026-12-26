# Onboarding r38 (vs koko `6b5042c`)

Base `origin/main` `28ce2f9`, branch `feat/onb-r38`.
Judge: v1 `efrizalde/koko` `6b5042c` (v0.5.0)
`apps/gpuix/src/onboarding/` + `dock/editors.ts`,
refs `parity/r5/reference-6b5042c/` (onboarding was
the worst surface at the r37 measure: 83.9400,
light 84.09 / dark 83.79).

## Hero geometry/copy (the measured gap)

v1 `Hero.tsx` moved since the 04b022b port; the
backdrop grid/camera/engine did not. Ported:

- Subline one line at width 680, copy drops "quiet":
  "…and ACP agents in one workbench."
- Lockup bottom pad 64 -> 56 (`padBottom` formula at
  820 high); scrim 860x390 bottom 22 -> 920x410
  bottom 12.
- Ghost row is kit md (h28, shared `ghost`), order
  Skip to workspace · Connect to another machine,
  gap 8. The reduced-motion caption is gone in v1.
- CTA pads back to source 22/12.
- Backdrop layer offset: v1 `computeBackdropGridMetrics`
  centres the overshoot grid at offsetLeft/offsetTop
  (-10/-8 at 1280x820); painting at 0,0 shifted every
  ASCII glyph (backdrop-top band 80.50). Grid metrics
  ported exactly (font scale, cols/rows, aspect);
  agents camera takes the same offset correction.

## Parity (Δ8 vs reference-6b5042c, CI 51905729720 snaps)

| frame | before | after |
| --- | ---: | ---: |
| onboarding light | 84.0871 | 96.3835 |
| onboarding dark | 83.7917 | 95.5181 |
| surface mean | 83.9394 | 95.9508 |

+12.0114 on the surface; projected 18-surface mean
93.3411 + 12.0114/18 = 94.0084 if other surfaces
unchanged (not re-measured; r37/r38 lanes move
others). Eye-checked light + agents snaps: disk,
lockup, CTA and ghost row land on the reference.
Residual is glyph raster/AA phase, dark trailing
light by 0.87 as before.

Gates: CI linux green at 1735bdf (fmt, clippy
-D warnings, cargo test --workspace, snap capture);
ohmyrust audit --changed 0 errors. Windows job
still in progress at record time.

## Agent detection (v1 `model.ts`/`agentsStore.ts`)

- `AgentState` + `derive_agent`: disabled >
  checking (no row) > update (unavailable with a
  binary) / missing > no-account harnesses
  (omp/OpenCode/pi) ready only with a real model
  listed (omp's on-device `apple` model excluded;
  `ModelRow` now carries `provider`) > account
  harnesses ready/signin/unknown from the account
  summaries already held. Unprobed never reads Ready.
- Capsule + card paint the v1 `STATE_WORD`; card
  header shows the cleaned version (`cleanVersion`),
  the v1 status note (update reason / missing /
  signin / unknown / models copy), and the account
  row (email or name, `+N`, "No account connected").
  Pill tones follow `statusPillTone`.
- Default follows v1 `pickDefault`: user pick while
  ready, else first ready in `AGENT_ORDER`;
  Continue writes that agent.
- Seeded scene unchanged in spirit: no catalog, all
  ready. Still owed: detection probes on scene entry
  (providers force-refresh + accounts + Cursor SDK
  status), reveal stagger, waiting/installing
  overrides, install/sign-in/update terminal sheet
  and browser sign-in actions, enabled switch.

## Editor select (v1 ProjectsScene workflow)

- `src/editors.rs`: v1 `dock/editors.ts` detection —
  macOS bundles, Windows install paths, Linux PATH
  tools, "Default app" off macOS — probed once.
- "Open files in" row in Coding workflow, hidden
  when no editor is detected; press cycles the
  select (settings-select pattern), pick persists
  as `koko.files.editor` in the device-local store
  beside the onboarding completion mark. Opening
  files in the editor remains the dock slice.

## Connect QR (v1 ConnectScene)

- Tile 144 -> 112 (98 QR), pair copy "Approve runs
  and read diffs on mobile.", "Scan in Koko Mobile",
  busy line "Checking pairing address…", empty copy
  is the generate sentence, and the open button
  reads "Generate pairing code" until a QR exists,
  then "Pairing options".

## Still owed (honest)

- Banner/What'sNew host: `banner_frame` artwork is
  ported but v1's hosts (`platform/WhatsNew.tsx`,
  `UpdateSurface.tsx`, `machines/NetworkIntro.tsx`)
  need release-history data, update state and the
  once-per-version gate; not faked onto a surface.
- Agent probes/actions above; QR/invite dialog
  (pair open still lands in Settings Devices);
  connect panel layout is not yet the v1 two-column
  anatomy; geometry still fixed at 1280x820;
  startup gate still owed in the shell.
