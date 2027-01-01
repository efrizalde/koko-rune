# r89 find: whole-word regex backtracking

Judge: koko v1 pin `4dcaca7`, `apps/gpuix/src/dock/fileFind.ts`
`findMatches`. v1 wraps the source for whole word:
`(?<![\p{L}\p{N}_])(?:source)(?![\p{L}\p{N}_])` under `gu`/`gui`,
so a trailing-boundary failure backtracks into the pattern for
another match at the same start. Verified against that exact
RegExp in node:

- `cat|catx` on `catx cat` → `catx` at 0, `cat` at 5
- `a+?` on `aa bb` → `aa` at 0
- `foo-bar|foo` on `foo-barx foo` → `foo` at 0, `foo` at 9
- `\w+` on `café x` → only `x` (no stop before `é`)

The port (`src/file_find.rs`) instead boundary-checked the one
preferred match and, on rejection, advanced one char into it —
losing `catx`, `aa`, and the first `foo` above.

Port: when only the trailing boundary fails, retry at the same
start with the boundary appended as a consuming suffix group
`(?:source)([^\p{L}\p{N}_]|\z)`; the `regex` crate's
leftmost-first preference then picks the same alternative JS
backtracking would, the suffix group's start is the match end,
and capture groups keep their indices. A leftmost retry hit
starting later means no alternative at this start satisfies the
boundary, and the old advance-one-char path stands (as it does
when the leading boundary fails, which no alternative can fix).
The retry pattern compiles lazily on the first such rejection.

Test: `whole_word_regex_backtracks_like_v1_lookahead` in
`src/file_find.rs`, covering the four cases above plus capture
groups on a retried match.
