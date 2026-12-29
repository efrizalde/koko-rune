# Pin chase: koko `fcd3d08` — 2026-12-29

Latest koko main re-verified 2026-12-29 ~08:55 WIB:
`fcd3d085dfb9362fca12b9713cb0e4eb4f1eea8f`, +160 commits
past pin `52d468052bbe46652f16a1d25bc5bf223afc7ca0`
(compare API ahead_by=160, behind_by=0; 320 files,
+24340/-774). Workspace version still 0.5.3 — no
release bump, but two real features landed.

## Delta audit (52d4680..fcd3d08)

Files by area: `crates/koko-daemon` 89, `apps/gpuix`
87, `apps/mobile` 62, `packages/koko-client` 52,
`crates/koko-protocol` 15, drivers 4, store 3, cli 2,
git 1, 5 root docs.

Desktop (port owed, r61 lanes):

1. **Agent browser per chat** (PR #2141): daemon
   `browser_use/` (CDP engine, guard, secret/password
   sign-in the agent never sees, live view) rides in
   bundled kokod; desktop surfaces are new:
   `agentBrowser/{Panel,View,CornerView,store,keys}`,
   settings `Browser.tsx` section, password card,
   Pal browser switch + group view, caption/status
   pinned bottom, paste-long-text whole. Protocol:
   `browser.{setup,status,command,input,frame}` +
   `browser_use` settings — additive, old client
   wire-compatible, surfaces port-owed.
2. **Tag Pals in regular threads** (PR #2266):
   composer Pal mentions (`palMentions`,
   `pal_mention_path`), `ThreadParticipantsPopover`,
   transcript `PalConsultationRow`, participant stack
   in right header cluster, Pal row icon motion.
   Protocol: `pal_mentions`, `pal_consultation_*`
   fields, all serde-default additive.
3. **Grapheme/character-whole fixes** (desktop +
   client): sidebar activity times separated + wave
   limited to subagent previews; usage cache reads in
   token totals + billions format; outline heading
   entity; schedules/steer/pal-preview shortened lines
   keep characters whole; avatar resize only GitHub
   hosts; pulls local image host root-dot refused;
   locale script kept; groups Windows folder paths;
   dictation dollar literal; queue-merge label;
   command-preview arrow file names; address/preview
   port-zero refused; media-types avif/heic/bmp/tiff;
   run-confirm carriage return; chat-links capital
   scheme; clone Windows/UNC paths.

Daemon/client/drivers/store/git changes ride inside
the bundled kokod build; client-package behavior the
desktop surfaces is in the list above. Mobile (62
files) is out of scope for the desktop port.

## What moved together

- `src/bundle.rs` `KOKOD_PIN` + module doc -> `fcd3d08`.
- `.github/workflows/ci.yml` bundled-kokod checkout
  `ref:` + comment -> `fcd3d08` (still v0.5.3).
- `docs/bundled-kokod.md`, all six
  `tools/refs/capture-v1-*.sh` `V1_REV`, six refs
  workflows (header, trigger branch
  `feat/pin-fcd3d08`, cache key
  `refs-addon-fcd3d08-v1`, artifact `*-refs-fcd3d08`),
  `tools/refs/README.md`, capture output dirs
  `reference-fcd3d08/` (dock/r2/r4/r5/v052),
  `.gitignore` whitelist added for
  `reference-fcd3d08` PNGs (52d4680 line kept).

## Refs / parity honesty

Existing reference frames keep their recorded
provenance. This delta changes desktop paint (agent
browser panel, Pal rows, sidebar/usage fixes), so
`reference-52d4680` frames are no longer exactly what
`fcd3d08` renders. Parity 96.4853 surface mean /
96.1965 per-image is vs reference-52d4680 (48 frames)
only — stale vs `fcd3d08`, never quote it as the
current-pin number. Re-capture at `fcd3d08` is
triggered by pushing `feat/pin-fcd3d08` (refs
workflows); parity must be re-measured against the
new frames with the pin named before any new
percentage is claimed. Owed: refs landing, parity
re-measure, r61 port lanes (agent browser, Pal
tagging, grapheme batch, behaviors-r60 gaps), Grope
device/scroll retest. Not release-ready: unsigned,
no device test.

Re-capture done 2026-12-29: refs-dock/r2/r4/r5/sidebar
workflows green on `feat/pin-fcd3d08` (runs 52429639460,
52429639506, 52429639508, 52429639477, 52429639544) and
refs-v052 dispatched green (52429858277); 60 frames
landed under `parity/*/reference-fcd3d08/` with manifests
naming `fcd3d08`. Usage-profile light judged visually:
real v1 paint (Most active strip, Activity By hour,
Subscription value). Parity re-measure vs these frames
owed before any new percentage.

Parity re-measured 2026-12-29 vs reference-fcd3d08:
seeded snaps from CI 52429639590 linux `snaps` artifact
(head 032b233) vs the 48 non-v052 frames, Δ8/255
whole-frame 1280x820, per-frame 2dp: **per-image mean
96.1371% — 3.8629 behind** (vs 96.1965 vs
reference-52d4680; -0.0594, delta paint moved under
near-same Rune paint). Worst editor-dark 94.47,
history-dark 94.86, notes-dark 94.94; best draft-light
98.24, sidebar selected 97.75/97.95. Including the 12
v052 frames: 93.3387 over 60 — NOT comparable: v052
scenes are weak/misaligned (usage-profile 72.42/72.73
is a scroll-position mismatch, Rune snap paints page
top, v1 ref paints Most-active section; queued-tray
74.10/78.19, settings-storage-dark 77.56,
composer-skill-insert 78.21/83.40 are real gaps or
seed drift to audit in r61/r62). Residual on the 48 is
still glyph phase/weight AA; literal 100 unreachable.
