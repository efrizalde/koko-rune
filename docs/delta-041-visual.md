# v1 0.4.1 delta, visual lane (12f9ba8)

Port of the two snap-visible items from the
`docs/v1-12f9ba8-delta` audit: the shared file/language
icon registry (00aa03d + 392c72c + 3b589cc) and the
Sidebar Activity row markers + tooltips (fc51519).
Source read at v1 `12f9ba8` (`packages/koko-client/src/
fileIcons.ts`, its test, `apps/gpuix/src/native/
diff-file-icons.ts`, `apps/gpuix/src/sidebar/rows.tsx`,
`Sidebar.tsx`, client `types.ts`); nothing cloned.

## File/language icon registry (`src/file_icons.rs`)

Registry as data, exact v1 tables: 110 brand marks
(name -> Simple Icons 16.41.0 CC0 path + brand colour,
post-392c72c rounding), 21 generic kinds with registry
colours, 132 basename signatures, 42 signature prefixes
(longest first), 258 extensions (compound candidates
from the first dot), 25 attachment MIME types.
Resolution order is v1's: exact basename, prefix,
extension; attachments fall back name -> MIME -> family
-> `file-text`; unknown files are `code-brackets`.
Ink marks (vercel, nextdotjs, apple, deno, unity, expo,
angular, netlify — 3b589cc) carry no colour and paint
the theme text colour. Generic kinds paint the desktop
identity glyphs (`diff-file-icons.ts` meanings at stroke
2.5 where v1 carries the variant): database, markup,
schema, key, binary, build are distinct contours, and
lockfiles get the lock glyph, not the settings gear
(`Cargo.lock` still resolves to the rust mark by
basename, a bare `*.lock` to lock).

Surfaces coloured from the registry, v1 sizes:
dock Changes rows 14px, Explorer/search tree files
14px (folders keep the pack folder), transcript
edited-files rows 16px, work-fold rows naming a known
file 13px, composer attachment chips 14px (name +
MIME). The old single-glyph choices (dock rust gear /
markdown badge, edited-card gear/circle, attachment
file/image glyphs) are deleted. Not ported surfaces
keep their glyphs: dock file tab, edited-card header,
PR file rows (no such surface yet), completion menu
and Skill page (no such surfaces yet) — they take
`paint_for_path`/`paint_for_attachment` when they land.

Tests port v1 `file-icons.test.mjs`: the 110-case
brand table, generic-kind table, duplicate-path audit,
ink-mark colour absence, every table target resolves,
attachment behaviour.

## Activity markers + tooltips (fc51519)

Per-thread state the markers imply now reaches the row:
daemon `ThreadRow` carries wire `worktree.branch` and
`updated_at`; unsent drafts are per-thread (v1
`composerDrafts[thread:<id>]`): leaving a thread
stashes its composer text, returning restores it, list
refreshes preserve it by id, and the selected thread's
marker reads the live composer.

Activity rows: title + relative timestamp (`updated_at`)
on the top line; project name on the bottom line with
the draft pencil (12px, muted 0.65, 12x18 box) and
worktree fork (12px, muted 0.55) at the bottom-right
under the timestamp. Projects rows keep both markers
on the top line (pencil after the title in a 16x16 box,
fork before the trailing status glyph), as fc51519
left them. Tooltips are Rune `El::help` with
`help_side`: "Unsent draft" and "Worktree: <branch>"
(right in Activity, top in Projects), aria labels to
match. The seeded Activity scene carries a draft, a
worktree, and both on one row, with timestamps old
enough for stable short-date labels.

Owed, named: the Pin/Unpin tooltip half of fc51519 —
Rune thread rows have no hover pin/archive action
buttons yet, so there is no button to tip; it lands
with the hover-actions surface. Rename/tagging marker
suppression has no counterpart state in the Activity
row yet (rename is Projects-only here).

## Snaps / Δ8

Refs are still 8e4c057 (0.4.0, pre-registry), so file
rows intentionally move away from them; numbers below
are vs those refs plus before/after vs the committed
parity snaps, not a 12f9ba8 parity claim. Re-capture at
12f9ba8 is the refs lane's call.

- dock-changes 89.40/89.53 -> 89.36/89.48, dock-files
  91.99/92.23 -> 91.94/92.18 (light/dark, whole-frame
  vs 8e4c057 refs; the small dip is the 0.4.1 registry
  marks against pre-registry refs), transcript
  88.86/89.27 unchanged, sidebar-selected 96.44/96.32.
  Before/after vs committed parity snaps: dock-changes
  99.02/98.84, dock-files 99.21/99.13, projects-activity
  98.80/98.76 (markers + timestamps seeded),
  composer-typed 99.96/99.96, transcript 100.00.
  Eye-checked light/dark: rust marks on .rs/Cargo.*,
  markdown badge on README.md/notes.md, green image
  glyph on checkout.png, Activity pencil/fork at the
  bottom-right under the Nov timestamps, live-draft
  pencil on the selected Projects row.
