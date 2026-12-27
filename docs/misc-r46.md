# Misc r46 — export thread dialog

Lane `feat/misc-r46` off origin/main `09a1116`. Judge:
koko v1 latest main re-verified `7d6028d` (v0.5.1,
`gh api` at lane start) = pin/refs/bundled kokod, no
chase owed. v1 read as text via `gh api` contents.

## Audit (owed candidates, verified at 09a1116)

- WhatsNew host: landed r41 (`src/whats_new.rs` overlay
  + About release history). NetworkIntro banner host:
  still owed (only gargantua artwork mentions).
- Dialogs: export/fork-turn/fork/report/crash still
  absent (no dialog kinds; header menu painted only
  "Merge branch…" and only while merge-eligible).
- Toasts: agent/terminal stack landed; motion /
  hover-pause still owed (no hover state in
  `agent_toasts.rs` / `toast_stack`).
- Usage: chart + provider filter landed r42;
  plan-value section/dialog and ActiveHours heatmap
  still absent.
- Timezone: usage reset line still spells UTC
  (`features.rs` "Resets … UTC"); transcript clock /
  snooze presets likewise unconverted.
- Onboarding style picks: theme/mode apply live;
  backdrop/tool-density/diff-layout picks only record
  an intent string, icon-set/composer-style set local
  fields without the settings patch their Settings
  rows write.

Picked: **export thread** (`dialogs/ExportThread.tsx`,
94 lines + `exportThreadSpoken.ts`) — bounded, real
daemon work end to end, and it makes the header
actions menu paint for every real thread as v1 does
instead of only merge-eligible ones.

## Landed

- Entry: header actions menu (v1 TitleBar
  `header-export`, minWidth 208) gains "Export
  thread…" (download glyph) for any real selected
  thread, local or remote; "Merge branch…" keeps its
  eligibility gate and paints first, as v1 orders
  merge before export. Seeded rows (empty id) and new
  chat paint no menu, so seeded scenes are unchanged
  and no Δ8 is claimed. Sidebar context-menu entry
  (`thread-menu-export`) still owed — no thread
  context-menu surface exists yet.
- Dialog (`src/export_thread.rs` + `export_overlay`):
  512 wide, "Export thread", v1 description
  ("{title} as a ZIP: a readable transcript, a
  machine-readable thread file, and its attachments.
  Credential shapes are redacted.", "This thread"
  when untitled), "Preparing export…" while building,
  then file name + v1 summary (entries,
  attachments included/listed, `formatBytes` sizes),
  Close / Save ZIP, Saving… while busy, close and
  Escape refused while saving (v1 `dismiss`).
  Spoken line ported verbatim (`exportThreadSpoken`:
  preparing / ready with file+summary / saving /
  silent on failure) as the dialog status label.
- Build: `threads.export {thread_id}` routed to the
  thread's machine (relay RPC when remote, as other
  feature calls); refusal paints "Couldn't export
  the thread. {reason}" with Try again re-queueing
  the build (v1 ProblemLine + retry; the full
  problem-row treatment — kind look, Show details —
  is still owed repo-wide). Stale settles drop by
  request id + thread id (v1 effect cleanup).
  Offline build settles named through the same line.
- Save: `GET /exports/{export_id}` on the daemon
  origin with the local credential; remote rides the
  hub relay HTTP route `/relay/{machine}/http/exports/{id}`
  with a freshly minted `network.client_grant` as
  Bearer and the local credential as
  `x-koko-relay-auth`, mirroring the relay socket
  dial (route verified in v1 `route_auth.rs`).
  Percent-encoded ids, chunked decoding, truncated
  body refused against Content-Length, 404 =
  "The export expired. Build it again.", other
  statuses = "The export could not be fetched
  ({status})." — v1's exact words. Fetch/write/picker
  failure is the notice-pill toast "Unable to save
  export: {reason}" (v1 `toast.error`) and the dialog
  stands ready again; dismissed save panel keeps the
  dialog; saved closes it. Save panel filters ZIP,
  suggested name from the daemon.
- HTTP plumbing: `upload_target` generalized to
  `http_target(ws_url, suffix)`; upload and export
  share `http_exchange` (TLS handshake verified
  before any header, never downgraded) — upload
  request bytes and error words unchanged.

Named deviation: v1 streams the archive to the
chosen file (`saveExportFile`); here the bytes arrive
whole, then the panel opens. Same order the user
sees (fetch, panel, write), same file; a very large
export sits in memory meanwhile. Streaming to the
panel-chosen path is owed if exports grow teeth.

## Tests

- `export_thread`: summary/bytes v1 cases, parse
  refusal without id/name, dialog flow (stale retry
  drop, spoken lines, busy gates).
- `features`: open queues `threads.export` on the
  thread's machine, settle enables Save, one fetch
  per save, refused fetch toast + ready again, stale
  archive settle drops, bytes wait for the panel,
  close refused while saving.
- `daemon`: fake-origin fetches — local path +
  Bearer, relay path + grant Bearer + relay-auth,
  remote without grant never dials, 404/500 v1
  words, truncated refused, chunked decoded.

Local gate: `cargo fmt` clean; `cargo test export`
did not finish locally (first run OOM-killed in a
rune dep under 12-lane memory pressure, `-j1` retry
still compiling/linking the crate when the lane
bound ran out) — fmt/clippy/test gate is CI/merge
lane's, stated plainly, no local pass claimed.

## Still owed

NetworkIntro host, fork/report/crash (and other)
dialog kinds, sidebar thread context menu (export
entry there), toast motion/hover-pause, usage
plan-value + ActiveHours, local-time conversion
(reset line / transcript clock / snooze), onboarding
style picks persisting/applying, export streaming,
problem-row treatment. Not release-ready: unsigned,
no device test.
