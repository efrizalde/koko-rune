# Transcript r65 — git native previews slice (#2326)

Lane `feat/r65-transcript`, base origin/main `75d4e27`
(pin koko `44e1640` v0.5.7). Finishes the dirty
uncommitted r63 slice from `koko-rune-r63-transcript`
(`src/transcript.rs` + this doc); `src/transcript.rs`
was unchanged on main between `7f67289` and `75d4e27`,
so the slice reconciles verbatim, no conflicts. Judge:
koko `fa16153` (v0.5.5) for #2326,
`packages/koko-client/src/{toolActivity,
commandPreview,toolPreview}.ts` + `apps/gpuix/src/transcript/
ToolPreviewBody.tsx` read as text via `gh api`. Parity stands
transcript 88.5950 vs `reference-fa16153`; no new number
claimed — seeded frames carry no git tool rows, so seeded
paint is unchanged by construction. The drop is mostly the
composer single-row + own-message tint, other lanes.

## Delta triage

- #2347 send errors wrap + Use current branch: composer /
  branch tray, not transcript. Left to that lane.
- #2324 pasted thread references back to chips: composer
  editor, not transcript. Left to that lane.
- #2326 native diff/blob/grep/list previews: transcript.
  This lane.

## Ported (`src/transcript.rs` only)

- `single_shell_command` / `has_shell_composition`: one
  standalone command, leading dir-change hops stripped;
  chained, piped, redirected or substituted commands
  refuse native routing (v1 `singleShellCommand`).
  Lookup guards (`command -v x && x …`) not stripped yet.
- `git_subcommand_args`: global options (`-C`, `-c`, `-p`,
  `--git-dir`, `--no-pager`, …) skipped; an unknown global
  option is not a recognized git invocation.
- `git_show_blob_path`, `git_grep_target`,
  `git_list_target`: blob path (`<rev>:<path>`, index
  stages), grep query/scope (`-e` wins, value flags never
  the query, last pathspec is scope), ls-files/ls-tree
  plain-list gate (stage/tree/`-z`/`--format` rejected,
  ls-tree needs `--name-only`).
- `command_activity` git arm: status/diff/log as before
  but only standalone; `show <rev>:<path>` reads the file,
  `grep` searches, `ls-files`/`ls-tree --name-only` lists
  (path or "repository files"); mutating/chained git
  stays a plain command row. Kind changes flow into the
  run summary and live label.
- `tool_target`: blob read targets the file, `git grep`
  targets query+scope. Command input keys widened to v1
  `COMMAND_INPUT_KEYS` in activity + target + preview.
- `git_diff_preview` + `output_text` / `strip_ansi` /
  `looks_like_unified_diff`: a settled standalone
  `git diff` / commit `git show` whose output is a unified
  diff (no git error line before it, Antigravity envelope
  unwrapped, nonzero exit refused) paints through the
  existing `diff_block` in the open work fold
  (`member_rows`) instead of no body at all.

## Left (named, not hidden)

- Blob-read, grep-search and file-list preview *bodies*:
  labels/targets route natively, but the bodies need the
  per-row expansion state Rune lacks (v1 expanded tool
  result card; `ToolPreviewBody` search/list/read arms,
  clickable line links, file tree). Same for gitLog /
  gitStatus typography and the clipped-terminal
  "Earlier output omitted" cue.
- Lookup-guard stripping, `bash -lc` unwrap, actions/
  commandActions command extraction.
- Not release-ready: unsigned, Grope device + scroll
  retest pending.

## Latest-main note (5172639 + 44e1640, checked at finish)

Reconciled onto origin/main `75d4e27` (pin `44e1640`
v0.5.7; audits `docs/refs-5172639.md`,
`docs/refs-44e1640.md`). Transcript-relevant deltas
since fa16153, none ported in this bounded lane, all
named gaps, not silently absorbed:

- 5172639: inline audio rows (#2363, `ThreadAudio.tsx`,
  `isAudio` into `ThreadImage`), expandable submitted-
  answers row (#2429), approval end-cause rows (#2368),
  subagent branch/permission context icons (#2428) and
  Codex task names in hover (#2431), own-message tint
  moved to shared client (tint lane).
- 44e1640: merged-PR purple in transcript `PrCard`
  (#2439), markdown table images preview in chat
  (#2441, `markdown.tsx`/`ThreadImage.tsx`).

This lane stays the fa16153 #2326 slice. No new parity
number claimed; last measured transcript 88.5950 vs
`reference-fa16153`, no refs vs 44e1640 captured yet.
