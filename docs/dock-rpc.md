# Dock daemon RPC (lane A)

Recorded from v1 `efrizalde/koko` `b482d8f` (v0.3.2):
`packages/koko-client/src/types.ts`, `artifacts.ts`,
`pullRequests.ts` (`rowReason`), and the dock panes
`apps/gpuix/src/dock/{Diff,CommitHistory,Explorer,LinkedItems,Artifacts,Notes,parts,loading}.tsx`.
Editor save recorded R5 from `fileBuffers.ts`
(`saveBuffer`/`adoptRead`), `Explorer.tsx` (`FileViewer`
header/conflict/convert bars), `leaveGuard.ts`
(`leaveNotice` copy) and `autosave.ts` at the same pin.
Shapes live in `src/dock_rpc.rs`; the daemon client
(`src/daemon.rs`, `task::serve`) runs them; `src/dock.rs`
renders. Seeded parity scenes (`Dock::seeded`) never fetch
and paint the same consts as before this lane.

## Calls per pane

| Pane | v1 call(s) | Params |
| --- | --- | --- |
| Changes | `git.status`, `threads.diff`, `threads.checkpoints` | `{thread_id}`; `{thread_id, source, include_patch:false}`; `{thread_id}` |
| History | `git.log` | `{thread_id, limit:100, offset, all_branches, query?}` (250ms search debounce) |
| Explorer | `files.list`, `files.search` | `{project_id, path}` per expanded dir; `{project_id, query, limit:80}` (200ms debounce) |
| Editor | `files.read`, `files.write` | `{project_id, path, max_bytes:2MiB}` (v1 `EDITABLE_BYTES`); save `{project_id, path, content, expected_version?, encoding?, convert_to_utf8?}` (absent optionals omitted, v1 `?? undefined`) -> `{version, size}` |
| PRs & issues | `github.pr.list`, `github.issue.list` | `{project_id, state, limit:100}`; issues add `offset:0` |
| Artifacts | `threads.artifacts.list` | `{thread_id, before_seq?}` for older pages |
| Notes | `notes.list`, `notes.update`, `notes.create` | `{}`; thread-note save `{thread_id, expected_revision:0, body}` after 500ms idle; new note `{scope, project_id, title:"", body:""}` |
| Environment | `git.commit`, `git.push`, `github.pr.create` | `{thread_id}`; notice copy is v1's toast text |
| Publish | `threads.send` / `queue.add` | v1 `publishArtifactPrompt` text part |

Diff sources are v1 `DiffSource` objects
(`thread|turn{turn_id}|uncommitted|staged|branch{base?}|commit{commit}`).
Turn/Commit sources wait for checkpoints/history before
diffing (newest turn/commit picked first, as v1); a
`no checkpoints yet` diff error is suppressed (v1), git
status still paints. Generated files sort last. PR row
reasons fold v1 `rowReason` precedence at parse time.
Artifact cards fold v1 `artifactView` (native Artifact
receipts only, claude.ai URL validation, published /
publishing / failed / completed).

## States (no faked data)

- Loading: skeleton lines (v1 `LoadingLines` rhythm);
  history `Loading history…`, links `Loading pull requests…`,
  artifacts `Loading artifacts…`, notes `Loading notes…`,
  tree rows `Loading…`.
- Empty: v1 copy — `No changes yet…` / `No changes in this
  source…`, `No commits yet.` / `No commits match “…”`,
  `Empty folder`, `No open pull requests` / `No matching
  issues` (+ Clear search), artifacts preview hint, notes
  list + Show-all footer.
- Error: `Couldn't {action}.` + daemon message + Try again
  (v1 `ErrorLine` shape); previous rows stay painted under a
  failed refresh. RPC errors settle per pane and never drop
  the session; transport loss mid-fetch settles
  `connection lost while loading`.
- Offline: PRs & issues shows v1 `Machine offline` empty
  state until connected; reconnect refetches open tabs.
  Context switch (thread/project) drops old data and
  refetches; stale settles are dropped by fetch key.
- Refresh triggers: `turn_completed` / `turn_failed` /
  `workspace_reverted` events refetch Changes/Artifacts/
  Explorer/File for that thread; `notes.changed` re-reads
  notes. Manual refresh buttons on Links/Artifacts.

## Leftovers (honest)

- Branch base picker (`git.branches` + base menu) not wired;
  Branch source uses the daemon's automatic base.
- Turn picker is a cycle button (`Choose turn`), not v1's menu.
- Diff patch view / Open all diff tab, per-file
  stage/unstage/discard, diff display menu: not ported;
  change rows and Open all open the file editor tab.
- Editor save landed R5 (feat/r5-docksave): editable
  buffer (v1 `editable` = text, untruncated, writable,
  <=2MiB; else v1 ReadOnlyNote + painted rows), dirty =
  text != base, header `Unsaved`/`Saving…` + encoding
  label, file-tab dirty dot, Save button, `files.write`
  with `expected_version` (typed-during-save stays dirty),
  conflict bar (Overwrite saves at once against the new
  version; Reload arms then Discard edits; copy is v1
  `leaveNotice`), convert-to-UTF-8 bar for legacy
  encodings, save error line (`Couldn't save {name}.` +
  Try again), dirty buffers stashed per path across file
  switches/tab close, clean buffer follows disk on
  refresh (`adoptRead`). Seeded editor scene unchanged.
  Editor timers/chord landed R5 (feat/editor-r28): ⌘S /
  Ctrl+S on the editor pane saves the buffer; the open
  file re-reads every 2s (clean follows disk, dirty
  raises conflict, not-found raises the gone bar with
  Save-to-recreate / Discard; transient poll errors keep
  the editor painted); autosave honours the persisted
  `editor.autosave` device pref (default off, 1s after
  typing stops, never over a conflict/convert/gone
  choice); closing a dirty tab asks Save / Discard /
  Keep editing as a bar (save closes only once it lands
  clean, discard drops the draft, file switches still
  stash silently).
  Owed, honestly: file-actions menu
  (Save/Wrap/Reopen-as/Open-in), the autosave delay
  slider (`editor.autosaveDelayMs`, 1s fixed here),
  multi-buffer tabs, syntax spans inside the live field
  (Rune field paints plain mono ink; seeded rows keep the
  tint), find-in-file, worktree threads still read/write
  the project root (`files.*`), not `threads.files.*`.
  Paint caps: read-only 1000 lines, gutter 5000.
  CONFLICT code `-32004` is dropped by the daemon
  client's message-only error settle, so conflict
  detection uses v1's own `/changed on disk/` fallback.
- PR/issue detail views not ported (rows are inert);
  sort cycles daemon/number/title instead of v1's sort menu;
  issues load the first page only.
- Artifact preview opens the source file tab (no webview
  ticket); Open in Claude / Share paint the URL as a notice
  (no browser opener yet); publish always sends
  (`threads.send`), never queues for a running thread
  (sidebar rows carry no running status here).
- Notes: no Notes page (Show all inert), note rows inert,
  saved thread note paints its preview instead of the note
  editor, new-note creates an empty note immediately
  (v1 opens a quick-note draft first).
- Group/coordinator threads, additional folders
  (`root_id`), and remote machines are not modelled; the
  bundled kokod own-app identity is unchanged.
