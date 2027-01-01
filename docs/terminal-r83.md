# Terminal r83 (OSC 133 exit code as JS number)

Lane `feat/r83-terminal` off `e45db3e` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`shellMark`, `Line.exitCode: number`).
Seeded scenes stamp no such codes, so no parity
snap; terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs` only)

The behaviour item left named by r82. Rune parsed
the OSC 133 `D` code as `i32`; v1 runs
`Number(rest.slice(split + 1).split(';')[0])` and
gates on `Number.isInteger`, storing a JS number:

- New `ExitCode` (finite-integer `f64`, `-0`
  normalised) carries the mark on grid rows,
  completed lines, paint rows and the partial
  line, replacing `i32` there. Daemon/process
  exit codes stay `i32`, as v1 keeps those apart.
  The paint label in `src/rest.rs` needed no
  change: `code == 0` and `{code}` go through
  `PartialEq<i32>`/`Display`.
- Parse is the full JS string-numeric grammar:
  surrounding JS whitespace (incl. NBSP/BOM, not
  NEL), empty is 0, signed decimal with optional
  fraction/exponent (`7.`, `.5e1`, `1e2`, `08`),
  unsigned `0x`/`0o`/`0b`. Rejected as in v1:
  `1.5`, `Infinity`, `1e400`, `-0x10`, `1_000`,
  `0x`, `0b2`, junk — and a rejected code still
  consumes the pending command, as v1 clears it
  before the gate. Extra `;` fields after the
  code stay ignored.
- Values round as JS numbers do, past `i32` and
  past 2^53 (`9007199254740993` stamps
  `9007199254740992`); non-decimal literals
  convert with exact integer arithmetic and one
  round-to-nearest-even, so `0x20000000000003`
  stamps `9007199254740996`, not a double-rounded
  neighbour.
- Display is JS `Number::toString` for integers:
  plain digits below 1e21 (`1e20` prints all 21
  digits), shortest exponential at/past it
  (`1e+21`, `-1.23e+25`).

Test: `osc133_exit_code_js_number_match_v1`
(accepted/rejected forms cross-checked against
Node's `Number`, extra-field and
consumed-on-reject cases); existing mark tests
now read codes in display form.

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted tests and clippy after push (results
  recorded in the lane report; CI is the heavy
  gate).

## Left (named, not hidden)

- Dark glyph-weight AA (shared text); header
  icon fringe (dock paint). SGR blink/overline
  unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.
