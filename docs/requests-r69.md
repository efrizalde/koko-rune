# r69 requests: command well is v1 CodeWell (shell.ts)

Judge: v1 `4dcaca7` (v0.5.8) read as text via `gh api`
(`requests/shell.ts`, `shell.test.ts`, `Card.tsx`
CodeWell/CodeLine/useCardTokens). Closes the two r68
owed items "shell token colouring in the command well"
and "v1 also splits command operators into rows
(`shell.ts`), not ported here".

Fixed (`src/settings.rs` requests sections only):

- `split_shell` ports v1 `splitShell` 1:1: splits on
  `&&`, `||`, `;`, `|`, `|&`, background `&` and
  unquoted newlines; quotes, escapes, `$(…)`, `(…)`,
  `((…))`, `${…}`, backticks, `[[ … ]]`, comments and
  heredoc bodies never split; redirections (`2>&1`,
  `&>`, `<&3`, `>|`) and `case` terminators keep their
  operator; a stray/dangling operator or a split that
  would lose a character returns the command whole.
- `command_rows` + gutter: `$` for the first/new-line
  command, the operator itself otherwise, gutterless
  heredoc body rows; gutter column 22 wide, operator
  600 in op ink (`#0160bd` light / `#8cc1f4` dark),
  `$` tertiary. Was: one `$` and the raw command text.
- `shell_tokens` ports v1 `shellTokens`; CodeLine
  colours: command full text ink, arg ink 0.8, flag /
  comment / `VAR=` ink 0.52 light / 0.56 dark, string
  `#1a7f37` / `#9fd3a6`, redirection op ink at 600,
  body rows flag ink. Mono 12/18, tokens wrap as a row.
  Was: whole well flat `dim(0.88)`.
- `clamp_command_rows` ports v1 `clampRows` (84
  columns): clamp counts wrapped lines, a single row
  longer than the 6-line budget is cut with `…`,
  "Show all N lines" N is the wrapped total, expanded
  command well has no cap (was: source-line clamp and
  the plan 60-line cap also applied to commands).
  Command cards are Bash/bash/shell tools plus the
  seeded card (no tool name, exact v1 title); edit /
  generic mono wells keep the old `$` rendering.

Tests: `shell_well_matches_v1_shell_ts` ports the
`shell.test.ts` cases for chains, quotes, redirections,
comments, `[[ ]]`, heredoc rows, dangling operators,
token roles and clamp/wrap counts. Local: `cargo fmt`
on the touched file, and the pure shell functions plus
that test extracted and run standalone with rustc
(passed); the in-crate targeted test was killed after
18m still compiling dependencies under 12-lane CPU
starvation, so full test/clippy is left to CI.

Still owed, named plainly: cmd/ctrl-E expand shortcut
(link click works; no window key handler wired for it),
arrow-key highlight movement and digit/Enter answering
(hint paints, rows are click-only; highlight is always
row 1), decline-note field, NotesWell checklist clamp,
StatusRow / sending / cancelling states, AccountCards /
Activity / PlanStrip / ScheduleCard / TypingHint /
VisualAnswer surfaces. Seeded requests scene shifts:
the seeded command now paints token colours (command
ink, flag ink) instead of flat dim; no parity %
claimed. Not release-ready: unsigned, no device test.
