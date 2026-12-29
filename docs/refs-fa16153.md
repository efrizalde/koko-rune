# Pin chase: koko `fa16153` (v0.5.5) — 2026-12-29

Latest `efrizalde/koko` main
`fa16153e928aeafee65ac7666f0900a550b897dc` (merge PR
#2353, release bump 0.5.5), verified by ls-remote at run
start. Previous pin `e8bec33` (v0.5.4).

## Delta audit (e8bec33..fa16153)

106 commits, 266 files, +13860/-1433. NOT version-only
(unlike fcd3d08..e8bec33). Desktop/daemon surfaces that
affect the port, grouped:

- Swarm: Antigravity swarms visible in desktop+mobile
  (#2272), swarm command-deck redesign — new dock
  `Swarm.tsx`/`SwarmCanvas.tsx`/`SwarmConstellation.tsx`/
  `SwarmDeckParts.tsx`/`swarmStore.ts` (~2300 lines new).
- Composer: single-row started chat until draft grows
  (#2322, `singleRow.ts`), pasted thread references back
  to chips (#2324), send errors wrap + offer current
  branch (#2347).
- Sidebar/titlebar: pending next-turn model in thread
  lists (#2323), thread-details vs right-sidebar icon +
  bottom divider (#2329).
- Settings/transcript: own-message bubble tint (#2328),
  provider startup/wake-up status (#2331), git diff/blob/
  grep/file-listing native previews (#2326 + follow-up).
- Shortcuts/updates: system-wide show-window chord
  (#2334), older-local-daemon rail warning (#2333).
- Agent providers rebuild + reliable updates (#2352);
  chat-history message search + isolated thread reads
  (#2325); delegate launches pause on provider limits
  (#2332); approval auto-block/system causes distinct
  from declines (#2327); ACP nested-session subagent
  runtime tasks (#2337).
- Long tail of grapheme/whole-character, size/count unit
  (1M/1.0M/1 MB), BOM-config, FLAC, video fullscreen,
  Pal model-label fixes — mostly daemon/mobile, several
  desktop-visible.

## What moved together (this run)

- `src/bundle.rs` `KOKOD_PIN` -> `fa16153` (v0.5.5);
  `.github/workflows/ci.yml` bundled-kokod checkout ref.
- `src/whats_new.rs` `APP_VERSION` 0.5.4 -> 0.5.5;
  `assets/release-history.json` copied verbatim from v1
  fa16153 (51 entries, 0.5.5 first).
- `docs/bundled-kokod.md`, all six
  `tools/refs/capture-v1-*.sh` `V1_REV`, six refs
  workflows (header, cache key `refs-addon-fa16153-v1`,
  artifact `*-refs-fa16153`), `tools/refs/README.md`,
  `.gitignore` whitelist added (e8bec33 line kept).
- r62 settled lanes merged first (diff-audit, notes-keys,
  proto-fields) so the pin chase sits on top, neither
  clobbered.

## Not yet ported (delta backlog, next round)

The fa16153 desktop delta above is audited, not ported:
swarm deck, composer single-row, next-turn sidebar model,
own-message tint, provider startup status, show-window
chord, daemon-version rail warning, agent-providers
revamp, history message search. These join the 9 unlanded
r62 lanes as the next 12-worker round's slices. Bundled
kokod itself is fa16153, so daemon-side behavior (search
index, delegate pause, approval causes, ACP tasks) ships
with the daemon; the Rune UI for it does not yet.

## Refs / parity honesty

Parity 96.1371% per-image (48 frames) is vs
`reference-fcd3d08` only; no vs-e8bec33 or vs-fa16153
percentage exists until refs re-capture at fa16153
(triggered by this push: tools/refs/** + workflow paths
on main) lands frames under `parity/*/reference-fa16153/`
and parity is re-measured with the pin named. Frames WILL
differ where the delta paints (composer, sidebar,
titlebar). Not release-ready: unsigned, Grope device +
scroll retest pending.
