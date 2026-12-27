# Round 51 dock: file verbs + hunk stage in diff card (vs 7d6028d)

Lane `feat/dock-r51`, base origin/main `82dbaa8`.
Judge: v1 `7d6028d` (koko main re-verified at lane
start = pin/refs/bundled kokod) `dock/Diff.tsx`
(`FileDiff`/`FileGitActionRow`/`HunkActionRows`/
`hunkAction`/`actOnHunk`) + `dock/diffPatch.ts`
(`hunkPatch`) + `diffPatch.test.ts`, read as text.

Basics audit: dock parity is at the text-AA floor
(r49/r50: dock 95.1386 worst surface, editor-dark
94.28), editor save/find landed r45, diff tab r47,
split/word r48, hide-whitespace r50. Per-file
stage/unstage/discard already worked on the Changes
list rows, but the open-all diff card — where a
person actually reads the patch — had no verbs at
all: the card comment named it owed ("v1 mounts
them here too"), and hunk staging (behaviors-r49
§5) had no daemon seam. That is the slice.

Landed:

- File verbs in card: `diff_file_card` mounts the
  existing `file_action_row` under the header where
  v1 `fileActions` applies (uncommitted/staged
  source, daemon reported the file's
  `GitFileStatus`), even while the card is closed.
  Same state label, Stage/Unstage/Discard, discard
  confirmation naming what is lost, blocked reasons
  and busy disabling as the list row; only the 6px
  list gutter drops inside the card. One
  `confirming_discard` state serves both mounts, as
  v1.
- `dock_rpc::hunk_patch`: v1 `hunkPatch` ported —
  file header plus one hunk, bounded by the `@@`
  counts so a deleted `--` line cannot pose as a
  header; rename/copy/mode/binary/multi-file and
  incomplete bodies return `None` and stage by
  file; no-newline marker rides its hunk.
  `ChangeRow.status` now parsed from `threads.diff`
  so `hunk_stageable` can apply v1's gate
  (modified/added only, never binary/renamed).
- Hunk control placement as v1 `headerHunks`:
  split or word-diff layout with no whitespace
  filter carries "Stage hunk"/"Unstage hunk" on the
  hunk header row; otherwise labelled rows above
  the body ("Hunk 1 · Lines 1-3 · +1 −1", pad
  10/6/2), indexed against the raw patch staging
  uses even when whitespace filtering renumbers
  the shown rows. Truncated patches get neither
  (v1). Spoken label "Stage hunk 1 in path", key
  `stage-hunk-{path}-{i}` (v1 testId).
- Daemon seam: `DockFetch::GitHunk` →
  `git.stage`/`git.unstage` `{thread_id,
  paths:[path], patch}` (v1 `actOnHunk`; daemon
  validates the fragment, index only). Direction
  follows the source: uncommitted stages, staged
  unstages. Busy/blocked is a silent no-op with
  the control painted disabled (v1); settle
  notices "Staged hunk 1 in src/a.ts" and forces a
  changes refresh, which clears loaded card
  patches so the card re-reads the new diff.
  Failure lands in `action_error`, busy clears.

Proof: unit tests mirror v1 `diffPatch.test.ts`
hunkPatch cases (first/second hunk, past-end,
tricky `--` body, rename/binary null) plus
incomplete-body, no-newline marker and the
stageable gate; dock test queues the exact
`GitHunk` fetch with the cut fragment, proves the
busy second press queues nothing, settle notice +
busy clear, and verb direction by source
(uncommitted/staged/branch). Gate: ohmyrust audit 0 errors, fmt clean locally
(local cargo test starved under the swarm); CI
52092391959 linux green at `c6c18c3` (fmt/clippy
`-D warnings`/test/gates/snaps), windows in
progress at record.

Seeded scenes never open the diff tab and staging
is live-only (`staging()` excludes seeded), so
seeded paint is unchanged by construction; no Δ8
movement claimed, dock 95.1386 / editor-dark
94.28 stands.

Owed still (behaviors-r49 §5): rich-markdown/
binary diff previews, find-match row lighting in
split, commit-history picker, preview-tab
semantics, editor autosave delay slider /
multi-buffer tabs / dock resize, notes page.
Group-thread per-repo staging stays unmodelled
(v1 also stages group threads per repository,
not here).

Not release-ready: unsigned, no device test.
