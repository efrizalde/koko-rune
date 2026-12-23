# Owed: markdown outline + task checkboxes

Recorded from v1 `49fe014` (latest main, 0.4.3):
`dock/MarkdownPreview.tsx`, `dock/markdownOutline.ts`
(+ its test), `dock/taskList.ts`, `dock/previewRows.ts`,
`dock/filePrefs.ts`. This was the first item of the
round-5 owed list (markdown outline/checkbox, usage
dialogs, terminal VT, spaces filter, agent toasts);
highest value that lands complete in one lane — the
other four stay owed, named below.

## Landed

- `src/markdown_preview.rs`: v1's two line scanners
  ported piece by piece. Outline: ATX + setext headings,
  hidden inside fences/quotes/`<details>`/comments/
  indented code, inline markup stripped for labels
  (links/images/code/emphasis/entities/escapes),
  sections split per heading with the preamble first,
  depth filter, collapsed subtrees, hidden counts,
  collapse-all set, arrow/Home/End move targets. Tasks:
  top-level `- [ ]`/`1. [x]` items only (fences, quotes,
  details, HTML blocks/comments, indented code decline),
  prose/task segmentation, and `toggle_task` rewriting
  exactly one marker character past the front-matter
  offset, refusing a stale ordinal/state. Unit tests
  mirror v1 `markdownOutline.test.ts` plus task
  scan/toggle/segment cases.
- Dock preview (`src/dock.rs`): body renders as one
  keyed section per heading; with 2+ headings the
  184px outline rail paints (v1 geometry: 36px header,
  collapse-all/expand-all/hide, Depth H1-H6, 24px
  entries indented by level, fold chevrons, hidden
  counts, current entry marked). Entry press jumps via
  Rune `scroll_into_view_in` to the section box. The
  rail is one tab stop (`focus_group` on a list role:
  Up/Down/Home/End rove and stop at the ends);
  Enter/Space jumps (`press_on_return`), Left/Right
  folds/unfolds. Hidden rail collapses to v1's 28px
  show strip. Depth/hidden persist device-locally
  (`<app root>/md-outline.json`, v1 `koko.files.outline`
  semantics; seeded scenes never touch it);
  collapsed/active/task-error reset per file.
- Task checkboxes are interactive exactly when v1
  `canToggleTasks` allows: editable buffer, not
  conflicted. A toggle commits into the file buffer
  (dirty until Save; conflict/convert/autosave handling
  stays the buffer's), a stale toggle paints v1's
  refusal line (`md-task-error`). Ordered markers and
  nesting indent paint as v1; checked labels go
  secondary ink. If the per-section task count disagrees
  with the whole-body scan (a boundary the scanner reads
  differently), tasks stay plain Markdown rather than
  risk toggling the wrong line.
- Seeded scenes unchanged by construction (seeded file
  tab is `webhook.rs`, never a markdown preview); no
  v1 reference PNG for a markdown file tab, so no Δ8
  claimed.

## Owed, named

- Active-heading tracking while scrolling (v1 reading
  line): the rail marks the last jumped-to heading;
  Rune scroll observation for the document list is not
  wired here.
- Preview selection / Select-All claim, Escape-to-clear
  on property fields, other preview kinds
  (table/SVG/HTML/RTF), per-file Preview/Source pref,
  wrap-lines pref (`filePrefs.ts` other half).
- Narrow-width rail hiding: the dock column is fixed
  538px in this shell, past v1's 500px cutoff, so the
  rule is moot until the dock resizes.
- Rest of the round-5 owed list, untouched this lane:
  usage dialogs (pooled/redeem/pricing/quota-source,
  docs/usage-limits.md), terminal VT emulation
  (docs/terminal-r5.md), project space filter
  (docs/palette-commands.md), agent toasts
  (docs/notify-single.md).
