# v1 R3 dock reference captures at `b482d8f`

Dock reference snaps for R3, captured from v1 `efrizalde/koko`
`b482d8f493096d9081b78b3f6c6bad2edab4e5f8` (v0.3.2) via the
`refs-dock` CI workflow (local capture blocked on this machine:
no Vulkan ICD / `libxkbcommon-x11`, docs/refs-b482d8f.md).
PNGs land in `parity/dock/reference-b482d8f/` from a reviewed
artifact, with `manifest.json` (rev, seed, file sizes).

## What the dock actually is at b482d8f

Not seven fixed tabs. `dock/Dock.tsx` `PANELS` (regular thread):
Lineage, New side chat, Project/Map (coordinator only),
Activity, Changes, Review, PRs & issues, Devices, Artifacts,
Explorer, Notes, Tasks — plus document tabs (`file:`, `diff:`,
`browser:`, `terminal:`, `side:`). The R3 task names map to
real v1 surfaces:

| Scene | v1 surface |
| --- | --- |
| changes | Changes panel (`dock/Diff.tsx` list mode) |
| history | Changes panel, Commit diff source (`dock/CommitHistory.tsx`) |
| files | Explorer panel (`dock/Explorer.tsx`), src/payments expanded |
| editor | `file:project:src/payments/webhook.rs` preview tab (`FileViewer`/`FileEditor`) |
| pulls | PRs & issues panel (`dock/LinkedItems.tsx`), open PRs |
| previews | Artifacts panel (`dock/Artifacts.tsx`) |
| notes | Notes panel (`dock/Notes.tsx`) |

Geometry: default width 538, min 416 (`dock/store.ts`);
at 1280x820 with the 256 sidebar the dock is inline (not
overlay), 46px tab strip (`kit/Tabs.tsx`: 28px tabs, accent
underline), content card shrinks beside it.

## Seed

Fakedaemon `full` profile, "Transcript parity fixture"
(`tid(13)`, Alpha Service) selected, tail framed. The R3 dock
seed in `scripts/refs/fakedaemon.py` is one coherent Alpha
workspace behind that thread, so every scene views the same
repo: `git.status` (main, ahead 1, 3 dirty, GitHub remote, no
PR), `threads.diff` (webhook.rs +42/−18, retry.rs +87,
webhook_retry.rs +64/−6, generated Cargo.lock +12/−12),
`threads.checkpoints`, `git.log` (6 commits, HEAD a41f9c2),
`files.list` tree (docs/src/tests + Cargo files, src/payments
expanded in-scene), `files.read` webhook.rs source,
`github.pr.list` (4 open PRs: needs-review, ready, draft,
failing checks), `threads.artifacts.list` (published +
completed cards), `notes.list` (1 pinned + 3 project notes,
no thread note). Shapes follow `packages/koko-client` types
at b482d8f.

Note: `notes.list` previously answered empty; it now serves
the dock seed for every profile. No earlier scene paints
notes, so earlier references are unaffected.

## Harness

- `scripts/refs/capture-v1-dock.sh [out-root]` — R2 harness
  pattern: v1 checkout at the pinned rev, pnpm install, fork
  GPUIX addon, seeded daemon, Xvfb capture, PNG IHDR + RPC
  verification (threads.diff/git.status/git.log/files.list/
  files.read/github.pr.list/threads.artifacts.list/notes.list
  must all appear in the fakedaemon log), manifest.
- `scripts/refs/capture-dock.ts` — one launch per theme;
  scenes in sequence via the real user route (titlebar
  `dock-toggle`, `dock-add` menu), each panel tab closed
  before the next opens so strips match the Rune seeded
  scenes (editor keeps Explorer + file preview tab). Probes
  are v1 testids. Pointer parked on the titlebar so no hover
  paint is filed; Machines intro dismissed before probes.
- `.github/workflows/refs-dock.yml` — `ubuntu-22.04`, same
  packages/cache as `refs-r2.yml`, uploads `dock-refs-b482d8f`.

## Visual judging bar

By eye at native 1280x820 before filing: dock inline at the
right edge with one tab per scene (two for editor); seeded
sidebar/transcript exact; changes shows Environment rows +
4 files with +/− stats; history shows the commit graph list;
files shows the expanded tree; editor shows webhook.rs code;
pulls shows 4 PR rows; previews shows 2 artifact cards;
notes shows the thread-note field + 4 notes; no intro/toast/
menu/hover leftovers. Judge Rune snaps side by side with
`scripts/refs/side-by-side.py`; Δ8/255 alone is not a pass.
