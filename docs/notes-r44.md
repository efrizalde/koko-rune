# Notes + small fixes r44 (vs v1 9f61367 delta P2#9/#10)

Lane `feat/notes-r44`, base `b5e628e`. Judge: v1 PRs
#1893/#1882/#1906 (notes excerpt), #1888 (comparison
labels), #1889 (commit draft regen), #1912 (usage ring),
#1913 (selected button labels), #1878 (borrowed
attachments), read as diffs at 9f61367. Coherent subset
landed: the three items whose surface already exists in
koko-rune. The rest are named owed below with the exact
v1 semantics, not faked.

## Landed

- **Full usage ring for single-limit providers (#1912).**
  `features::rail_windows`: split 5h/Weekly arcs only
  when both windows exist; weekly-only, 5h-only, or
  other-quota providers paint one full ring from the
  tightest limit, label empty. Before, a lone window
  painted a half arc with an empty other half. Tests
  mirror v1 `railWindows.test.ts` (weekly-only, 5h-only,
  split, monthly) plus tightest-of-all for a single
  window beside other quotas.
- **Comparison-run labels in thread rows (#1888).**
  `threads.list` rows now parse `comparison_group_id`,
  `created_at`, `inbound`; `daemon::comparison_labels`
  ports v1 `comparisonLabels` 1:1 (live runs numbered
  oldest first, created_at then id; archived/inbound
  excluded; lone run unlabelled; archiving renumbers).
  Labels compute over the whole list in `apply_lists`
  and paint 11px secondary after the title in both
  Projects and Activity rows, never truncated (the
  title shrinks), and join the row aria label after the
  title. Owed inside this item: v1's fixed 7px digit
  cells (tabular digits so same-title rows truncate
  identically) — rune labels have no digit-cell form
  here yet, so 9-of-10 vs 10-of-10 widths can differ.
- **Borrowed-attachment marking (#1878), plumbing.**
  Composer `Attachment.borrowed` + stash
  `StashedAttachment.borrowed`: the marker rides
  stash → persist (`"borrowed": true` only when set,
  v1 spread) → restore, and fresh picks/pastes/declined
  question returns stay unmarked. Sending still
  references the same asset; chip removal already drops
  only the reference (no upload delete exists here).
  Honest limit: no surface in koko-rune yet *creates* a
  borrowed attachment — v1's origins (`partsToDraft`
  from a sent prompt: edit-from-here, recall,
  queued-message edit) are not ported; queued edit here
  still refuses attachment-carrying follow-ups. When
  one of those lands it sets `borrowed: true` and the
  rest of the chain already carries it.

## Owed, with v1 semantics recorded

- **Notes excerpt comment + code marking (#1893,
  #1882, #1906).** The whole Save-to-note surface is
  absent here: no transcript selection capture, no
  picker, no `savedMessageMarkdown`. Porting the pure
  functions unwired would be dead code, so they wait
  for the picker slice. Recorded v1 shape:
  `savedMessageMarkdown(text, title, threadId, seq?,
  excerpt?, comment?)` = blockquote (code excerpt keeps
  a fence inside the quote, language included; excerpt
  bounded at the 4000 quote cap + "Excerpt shortened."),
  then the trimmed comment when non-blank (whole-message
  saves too; a comment never bounds them), then
  `[From <title>](koko://thread/<id>?seq=<n>)`. Picker:
  one quiet "Add a comment (optional)" field under the
  note list; Enter saves to the highlighted note;
  disabled while saving. `codeSelectionLanguage
  (selection, source)`: fenced block names its language;
  indented block (4 spaces/tab, only after a blank line,
  never under a list item or quote, blank lines inside
  kept) and inline snippet (one-line selection occurring
  exactly once in the message) are code with `""`;
  spanning out, prose duplicates, or two languages =
  null. First/last picked lines may start/end mid-line.
- **Commit draft regenerated for the picked set
  (#1889).** No commit form exists here: the dock Commit
  button calls `git.commit` directly and the daemon
  generates the message; there is no message field, no
  Include-unstaged checkbox, no `git.commit_draft` call.
  When the form lands: track `GeneratedDraft {message,
  includeUnstaged}`; `draftIsStale` = untouched draft
  whose set differs from the picked set; toggling
  Include unstaged (or reopening) regenerates an
  untouched/blank draft for the picked set and clears
  the stale text first; edited text is never overwritten;
  a generation token drops late answers for a set no
  longer picked; commit success clears the tracked draft.
- **Selected button labels stay visible (#1913).** No
  webview/visual-figure surface exists here (HTML
  previews are inert parsed blocks), so there is no
  `--background` theme variable to fix. When figures
  land: the figure theme keeps the real transcript
  surface in `--background` (never `transparent`, so a
  figure inverting colours for its selected tab inverts
  against the seen surface), while the native wrapper
  keeps the visual canvas transparent; file/server
  previews keep the surface background.

Seeded parity scenes unchanged (no seed carries a
comparison group, a single-window provider, or a
borrowed chip). Not release-ready: unsigned, no device
test.
