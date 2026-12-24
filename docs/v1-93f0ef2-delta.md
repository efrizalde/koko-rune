# v1 delta `8b581ff` -> `93f0ef2` (v0.4.4)

Audited 2026-12-24 via GitHub compare API:
`8b581ff47460bc4f7a1307dbdbca21e2eaa9c5f4` ->
`93f0ef2566fe1a6571210f5c6392030e36190c8e` (koko main,
merge PR #1724, 2026-12-24T12:27:52Z; re-verified main
at lane start 2026-12-24 19:38 WIB). 21 commits,
27 files, 6 PRs. No version/seed-shape change — version
stays 0.4.4, seed strings do not move. (The intermediate
`9df1351` pin lane, PRs #1719/#1720/#1722/#1723/#1725,
is superseded by this chase, which adds PR #1724.)

- #1719 steered turns (17f041f drivers/claude +
  Transcript.tsx/Turn.tsx): a continuation segment
  (work after a settled segment, no second turn end)
  is a late report — it must not paint as running
  while the thread is idle, and its assistant text
  stays readable outside the work fold.
  `running = isLast && !end && (threadRunning ||
  (turn.running && !continuation))`.
- #1720 edit line counts across providers (3f21ed0,
  2a6621c, cafa187): `toolLineCounts` moves to
  `toolDiff.ts`, takes the tool output, and counts
  from the result's reported diff (structuredPatch,
  per-file results, metadata diff, ACP diffs,
  diffString, Codex changes incl. add/delete whole
  content, OMP hashline ranges, Antigravity
  Target/Replacement + Edits, Pi oldText/newText,
  Cursor fileText/linesCreated, replace-all only
  from the result, truncated result falls back to
  input, nested input copies count once), else the
  input. Grok `search_replace` is an edit, not a
  search. WorkRun passes `block.output`.
- #1722 shield vs local dialogs (445fff7):
  `shieldPriority(card, localDialog)` — card-less
  shield under every dialog (2), card over daemon
  dialogs (9) but under local ones (What's new,
  crash, report); focus stays in the local dialog.
- #1723 daemon macOS git stub (05bb9e1, koko-git
  +240): never spawn the developer-tools git stub.
  Daemon-side; arrives via the bundled kokod pin.
- #1725 mobile find queued/held sends (c933614):
  mobile only, no desktop surface.
- #1724 Read image preview (922cb3d): clicking a
  Read filename opens the saved result image
  (asset/inline) when the temp file is gone;
  single-path chips only. Fixture wording: grouped
  reads of images read "Read 2 images".
- Client reconnect (0103479): a timed-out call on a
  still-open socket is not resent (only after a real
  reconnect, command-id deduped).

## Port in this lane

- `search_replace` classified edit (transcript.rs).
- `tool_line_counts` ported to Rust (result-diff
  first, then input; v1 test table ported), tool
  output carried on `ToolCall`, counts painted in
  the member row (`+N` added ink, `−N` deleted ink,
  12px, suppressed on error / zero) as in WorkRun.
  Rune had no counts display before this delta.
- Continuation segments: parser opens a new
  continuation turn for response entries after a
  turn summary; `turn_is_live` takes the 93f0ef2
  rule (late report idle = not live; thread running
  still live).
- Shield layering: card-less shield (300ms delay /
  Welcome click-block) paints under dialog overlays;
  the card still covers daemon dialogs. Rune has no
  What's-new/crash/report dialog yet, so the
  local-dialog half lands with those surfaces.

Owed, named: Read-filename saved-image preview
(rune has no file-chip click / image viewer surface
yet — lands with it, result-image plumbing named
here); What's-new/crash/report dialogs + their
shield exemption; grouped-read "Read N images"
summary wording (rune run summary does not count
image reads apart yet); client resend-on-reconnect
(rune daemon client has no command-id resend to
guard — no repeat-on-open-socket path exists).
Mobile find queued sends: not a desktop surface.
Daemon/driver changes ride the kokod pin bump.
