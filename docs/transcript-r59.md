# Transcript r59 — native Koko tool labels

Lane `feat/transcript-r59`, base main `2d39651`.
Judge: koko `74e7be7` (v0.5.2, app code identical to
`a29d4c6`), `packages/koko-client/src/toolActivity.ts`
(`nativeActions`, `toolLine` order) +
`nativeToolResult.ts` (`nativeName`) read as text via
`gh api`. Parity stands 96.4961/96.2044, transcript
95.8450 vs the `a29d4c6` refs; no new number claimed.

## Audit

Owed transcript items re-checked: code fold (findpar-r58
left; needs expand state through the pure markdown paint
plus find expansion, not bounded here), reasoning/tool
raw-text and older-history paging (substrate), pin action
+ environment list (tt-r54, larger surface), computer
label rows (transcript-r30). The computer rows turned out
to be one arm of a wider gap: v1's whole `nativeActions`
table was missing, so every Koko-native call outside
notes/tasks/orchestration/preview — `koko_computer_apps`,
`koko_html_preview`, `koko_git`, `koko_ask_user`,
`koko_read_file`, `koko_list_files`, … — fell through to
the humanized row ("Using Koko Computer Apps" class)
instead of v1's tense-aware label. That table is the
bounded slice; find-jump files untouched.

## Ported

- `native_name`: v1 `nativeName` exactly —
  `mcp__koko__koko_git`, `mcp_koko_koko_…`,
  `koko.koko_git`/`koko/koko_…` and bare `koko_git`
  name `git`; digits, empty segments and lookalike
  prefixes name nothing.
- `NATIVE_ACTIONS`: 31 of v1's 32 `nativeActions`
  entries verbatim (live/settled), wired in v1
  `toolLine` order after preview-open, before the
  command arm. Detail from the first non-empty
  `title`/`path`/`section`/`query`/`app` input, as v1.
- Native `read_file`/`list_files` arms: read kind with
  the raw path (image reads say so), list kind with the
  raw path or `.` unnamed, per v1.
- Test `native_koko_tool_labels_match_v1`: computer
  live/settled, detail precedence, transport spellings,
  native read-image/list, lookalike/unknown fall-through.

## Left (named, not hidden)

- The secret-request `nativeActions` entry is not
  ported: its copy could not be read verbatim this lane
  (the fetched line was redacted in tool output), so
  that row keeps the humanized fallback rather than a
  guessed label. One line to add once read cleanly.
- Computer screenshots/app-name rows, code fold,
  reasoning/tool raw-text, older-history paging, pin
  action + environment list remain owed as before.
- Seeded scenes carry none of these calls, so seeded
  paint is unchanged by construction; no parity number
  claimed. Not release-ready: unsigned, no device test.
- Gate: `cargo fmt` on the changed file clean; no full
  local build (memory-bound lane), CI is the compile/
  test gate.
