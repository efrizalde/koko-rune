# Round 57 dock: artifact publish queues behind a busy thread

Lane `feat/docknotes-r57`, base `b49f2c2` (r55 report).
Judge: v1 `a29d4c6` `dock/Artifacts.tsx` (`publish`,
card verbs) + `dock/Notes.tsx` / `dock/LinkedItems.tsx`
read as text. PR sort/search is `feat/dock-r56`, not
duplicated here.

Basics audit: dock parity stays at the text-AA floor
(95.1386 worst surface, editor-dark 94.28 vs `a29d4c6`;
r55 report), Notes pane sections/counts/spoken landed
r37+, PR sort r56. The contained owed slice in
PR/Notes/webview depth: artifact publish never queued
for a running thread (behaviors-left §5) — the daemon
leg already carried `queue.add` vs `threads.send` on
`DockFetch::Publish.running`, but the dock hardcoded
`running: false`, so a publish check sent straight
into a running/approval-waiting turn. Card verbs also
ignored v1's gates: Preview/publish painted with no
source path, publish painted while already publishing,
and no busy state on any artifact verb.

## Landed

- Busy truth: `Dock.thread_busy` mirrored each frame
  by the main poll from the selected thread's status
  (`Running`/`Pending` = v1 `running`/
  `awaiting-approval`, like the `autosave` mirror;
  cleared on context reset, never set in new-chat).
  `artifact_publish` passes it as `running`, so the
  daemon leg queues via `queue.add` with v1's
  "Publishing capability check queued." notice, or
  sends with "Claude is checking which publishing
  tools are available." when idle.
- Card verbs (v1): Preview and the publish check only
  with a source path, Open in Claude / Share and
  versions only with a publication URL, no publish
  check while `Publishing`, publish label
  "Sending…" + disabled while a check is in flight.
  Seeded cards carry path/url so seeded paint is
  unchanged by construction; no Δ8 claimed.
- Busy disables: Refresh (publish/list/older in
  flight), path-field publish, and Load earlier
  artifacts disable while busy (v1 `disabled={busy}`).

## Tests

`artifact_publish_queues_behind_a_busy_thread`: busy
thread queues (`running: true`), second press while
in flight sends nothing, queued notice settles, idle
thread sends (`running: false`, URL carried).

Gate: rustfmt clean locally (local cargo skipped,
free <500Mi under the swarm); CI `52224816677` linux
success (fmt, clippy `-D warnings`, test incl.
`artifact_publish_queues_behind_a_busy_thread`,
no-JS/TS/Python gate, snap capture), windows still
running at record time.

## Owed still

- Artifact preview tab/dialog with webview ticket /
  browser fallback (`artifactFallback.ts`): Preview
  still opens the source file tab. PR/issue detail
  views, issues pagination, Notes page/gallery,
  quick/thread draft persistence, image diff compare,
  dock resize (behaviors-left §5).

Not release-ready: unsigned, no device test.
