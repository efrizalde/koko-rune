# Branch base picker (r33, v1 3a8730e)

Recorded from v1 `apps/gpuix/src/dock/Diff.tsx`
(`DiffBaseMenu` + `DiffPane` branch leg) and
`DiffBaseMenu.test.tsx` at koko main `3a8730e`:

- Candidates load once when the Branch source first shows:
  `git.branches{project_id, include_remote:true}` ->
  `{branches:[{name, is_current, upstream?, committed_at,
  remote?}]}`. A failure is silent — the automatic base
  still works.
- Trigger in the caption row: `Base: {picked ?? automatic
  ?? 'automatic'}` (automatic = the branch diff's resolved
  `base`). Caption: `Branch against {picked ?? resolved ??
  'the base branch'}, merge-base … to working tree`.
- Menu: `Automatic[ · {automatic}]` checked when nothing
  picked; candidates exclude the current branch, checked
  when picked. Picking sets `source={kind:'branch', base}`
  (`base:null` = automatic) and re-diffs; find patches
  clear. The picked base survives source switches.
- Past 32 candidates (`BASE_PAGE_SIZE`) the menu gains a
  `Search branches` field and Previous/Next paging with a
  `{start+1}–{end} of {total}` footer; search reaches
  beyond the visible page, exact-case hits rank before
  folded-only hits, no match reads
  `No branches match “{query}”`. Search/page reset on
  open/close. A short list stays a plain menu.

Before this lane the port always diffed
`DiffSource::Branch{base:None}`: no `git.branches` call,
no picker (behaviors-left §4). The fake daemon already
answered `git.branches`.

Port: `DockFetch::Branches`/`DockData::Branches` +
`parse_branches`/`base_matches` in `src/dock_rpc.rs`,
daemon leg in `src/daemon.rs`, state + in-flow menu
(file-actions shape, seeded scenes untouched) in
`src/dock.rs`. Tests port the v1 paging/search cases and
the ask-once/pick/re-diff flow.

Deviations, named: search folding is case-only (v1
`foldSearchText` also folds diacritics — search lane's
fold, not faked here); menu paints in flow under the
header instead of as an overlay popover (house shape for
dock menus); Enter-to-pick-first in the search field is
not wired (no submit seam on the dock search field).
Diff display menu (sliders) stays owed: its settings
(layout/palette/whitespace/word/rich-markdown/default-open)
act on the patch body, which this pane does not render
yet — toggles without effect would be fake.
