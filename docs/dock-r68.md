# Round 68 dock: repo filter, search announcer, size label

Lane `feat/r68-dock`, base `ff431ce`, judge koko
`4dcaca7` (v0.5.8). Evidence: `docs/refs-4dcaca7.md`
preview section, `parity/dock/reference-4dcaca7/`
frames (changes/files/history/notes/previews, light
read; parity tree is sparse-excluded in this
worktree, frames read via `git show`), v1 source at
`4dcaca7` read as text via gh api (`previewFiles.ts`,
`Explorer.tsx`, `Diff.tsx`, `diffRepoFilter.ts`,
`fileSearchStatus.ts`, `documents.tsx`,
`commitHistory.ts`). No parity number vs `4dcaca7`
exists yet; none claimed here.

## ZIP archive listing: verified, one label bug

The r67 listing is complete against v1
`ArchiveListingView` (`Explorer.tsx`): summary
(capped count leads, grouped thousands, size,
"nothing has been unpacked", wraps), entry rows
(middle-truncated names at the same name budget,
directory ink, size/`locked` meta, `Unnamed entry`),
empty state title, ZIP/JAR/WAR/EAR gate, and the
"could not list" vs "does not preview archives yet"
note split. Still owed, unchanged: hover tooltip
with the full breakable path and the empty-state
archive glyph (no tooltip substrate / archive icon
in Rune yet).

One real bug inside it: `file_size_label` promoted
only at a full 1024 of a unit, so a file just under
1 MB read "1024 KB" in the archive summary, entry
meta, and binary note. v1 `fileSizeLabel` promotes
at 1023.5 (the r66 fix landed in `dock_rpc.rs`
`format_bytes` but not this copy). Fixed with the
same boundary, tests at 1,048,063/1,048,064 bytes.

## Landed

- Changes repository filter (v1 `diffRepoFilter.ts`
  + `Diff.tsx` header): group-thread changes can
  narrow to one member repo. "Repository" label +
  All/member segmented (basename labels) in both
  the Changes list and the open-all diff tab,
  shown only when `diffRepoOptions` says so (more
  than one changed repo, or a filter chosen whose
  repo went clean — the control stays with a way
  back to All). The path filter and find now run
  over the repo scope (`sourceFiles`), the filter
  title denominator is the repo scope, and the
  empty list reads "No changes in <repo>. Other
  repositories have changes." when the chosen repo
  is clean but others changed; path-filter-empty
  keeps "No files match this filter." Filter
  resets on thread switch. Deviation: Rune's dock
  has no group-thread flag, so the row keys off
  member repos the daemon reported instead of v1's
  `group` guard; seeded scenes (no member repos)
  paint unchanged.
- Explorer file-search announcer (v1
  `fileSearchSpoken`): zero-size polite status
  region naming the settled query's count
  ("Searching files." through debounce/round trip,
  "No files match …", singular/plural, 80-cap
  "More may be available", silent on failure and
  empty query). Live only.
- `file_size_label` 1023.5 promotion, above.
- Tests: `repo_filter_and_file_search_spoken_match_v1`
  (options/empty-label/spoken cases from the v1
  modules) plus size-boundary asserts in the
  archive test.

## Owed still (named, not started)

- Archive entry tooltip + empty glyph (above).
- Tab menu Duplicate/Mute (browser documents) and
  Open in main (file/diff documents): Rune has no
  browser pane or main-tab document host yet.
- Dock resize/shared width, tab drag reorder,
  pointer-anchored tab menu (r66 list).
- Content-search spoken line: Rune Explorer has no
  content-search mode yet, so `contentSearchSpoken`
  has nothing to announce.
- Group label in the files header
  (`changedReposLabel` with member count): needs
  the group/member model the dock lacks.

Gate: `cargo fmt` applied; `cargo check` result in
the lane report. No full test/clippy run in-lane;
CI on push is the compile/clippy/test gate.
Not release-ready: unsigned, no device test.
