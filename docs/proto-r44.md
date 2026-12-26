# r44 protocol tail (v1 9f61367, v0.5.1)

Lane `feat/proto-r44` off `origin/main` `b5e628e`
(pin/bundled kokod already `9f61367`; `threads.list`
`complete` already landed). Judge: v1 `9f61367` source
read as text via `gh api` (protocol `model.rs` /
`methods.rs` / `network.rs` / `pal_packages.rs`,
client `threadProblem.ts` / `steering.ts` / `types.ts`,
desktop `sidebar/statusLabel.ts` / `sidebar/rows.tsx` /
`ThreadPage.tsx` / `requests/ComposerTray.tsx` /
`composer/store.ts`, daemon `github.rs` stash guard,
`platform/releaseHistory.json`). v1 code not run locally.

## Landed

- **Thread problem surfacing.** `ThreadRow.problem`
  parses wire `problem` tolerantly (unknown spelling =
  no problem, v1 `from_stored`); the row carries it into
  the sidebar `Thread`. Status label precedence is now
  pending > working > **Damaged** > failed > unread >
  pinned (v1 `statusLabel.ts`), glyph is the failed
  octagon even for archived/pinned damaged rows. The
  open damaged thread shows the problem row ("This
  thread cannot be read" + v1 body, archived wording
  when archived) where the composer was, and `can_send`
  refuses. Copy verbatim from `threadProblem.ts`.
- **Git stash id/`expected_id` model, no fake UI.**
  Rune has no stash surface; none was invented.
  `dock_rpc::GitStashEntry` (`index` shifts, `id` stable,
  empty from pre-guard daemons), `parse_git_stashes`,
  and `GitStashAction::{Apply,Pop,Drop}` whose `params`
  always send `expected_id` from the picked entry (plus
  optional `root_id`). An id-less entry is refused
  locally in the daemon's own words ("Update Koko to
  apply, pop or drop a stash safely. Nothing was
  changed.") instead of being sent index-only to a
  daemon that would refuse it. The Environment stash UI
  itself remains owed as its own surface.
- **Feature-string gating.**
  - `pals.queue.join.v1`: `features::PAL_QUEUE_JOIN_FEATURE`
    + `supports_pal_join`, folded from `daemon.info`
    into `pal_queue_join_supported` (same seam as
    `queue.pause.v1`). Queued tray: a Pal row offers no
    Steer only when the daemon joins the queue itself;
    an older daemon (remote override) keeps Steer. The
    wait note is v1 `palQueueNote` ported pure
    (awaiting-approval line, joins = silence,
    cursor/grok-build confirm-later and non-steerable
    agents = "<Pal> reads this next", Antigravity joins
    only from 1.5). `can_steer` gains `grok-build`
    (9f61367 `STEERABLE`). Limitation, named: the note
    reads provider kind/version from the composer agent
    catalog, not the Pal thread's own provider (rune
    does not retain Pal thread rows); same kind in the
    ordinary open-Pal flow.
  - `pals.transfer.heartbeat.v1`:
    `pals_rpc::PALS_TRANSFER_HEARTBEAT_V1` +
    `transfer_heartbeat_supported`, carried on
    `MoveTarget.heartbeat_import`. It never blocks a
    move: a receiving machine without it still takes
    the Pal, the heartbeat just does not import (v1
    `peer.pals.adopt` `heartbeat_imported` semantics).
    No move-dialog paint added — v1's client does not
    gate or label it either; the model is ready for the
    heartbeat lane.
- **What's new 0.5.1.** `assets/release-history.json`
  replaced verbatim with v1 `9f61367`
  `releaseHistory.json` (0.5.1 first, 2026-12-27,
  "Pals can take a message at any time…"; 0.5.0 second),
  `APP_VERSION` 0.5.0 -> 0.5.1, so Settings > About and
  the one-time dialog name the pin's release.

## v1 delta audit: 9f61367 -> 0980a66 (+5)

Checked 2026-12-27 via GitHub compare API; `0980a66`
is still koko `main` head at audit time. 5 commits
(2 first-parent merges #1944, #1946), 24 files, all
under `apps/gpuix` plus `THIRD_PARTY_NOTICES.md`.
Desktop perf only:

- Blood WebAssembly PNG decode for large RGBA Pal
  avatars + scanline-sampled RGB/RGBA crops
  (`apps/gpuix/blood/`, `pals/pngRows.ts`,
  `pals/squarePng.ts`).
- Transcript perf: stale pane snapshots released,
  find/search and render work reduced
  (`find/model.ts`, `state.ts`, `transcript/warm.ts`,
  `WorkRun.tsx`, composer-mention tweak), with perf
  harness notes/tests.

No protocol, daemon, store, client-package, or mobile
files; no new methods, feature strings, settings keys,
or copy. Nothing to port for protocol/behaviour
parity, and no seeded scene changes shape (avatar crop
pixels could move at most sub-AA). Pin stays `9f61367`
until a delta with surface/behaviour lands; parity
numbers remain vs 6b5042c refs, stale vs latest, as
already labelled — this +5 does not change that
labelling.

## Owed

- Environment git-stash UI (list/create/apply/pop/drop
  rows) on top of the model above.
- Pal thread provider kind/version retained for the
  queue note (see limitation).
- Heartbeat settings UI + `pals.heartbeat` (own lane);
  `heartbeat_import` paint only if v1 grows one.
- Not release-ready: unsigned, no device test.
