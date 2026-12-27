# Round 53 dock/editor behavior: multi-buffer file tabs + preview (vs 7d6028d)

Lane `feat/dockbeh-r53`, base origin/main `4ac3d56`.
Judge: v1 `7d6028d` (= pin/refs/bundled kokod)
`dock/store.ts` (`openDockFile`/`closeTab`/
`dirtyDockBuffer`, `DockState.preview`) +
`dock/store.test.ts` preview cases +
`dock/Explorer.tsx` activate (single click preview,
double click keep) + `dock/Dock.tsx` TabStrip
(preview italic, per-tab dirty), read as text.

Basics audit: diff stage/discard + hunk verbs landed
r51, autosave delay r52, editor find/replace r45.
The editor still had ONE file tab: opening a second
file replaced the first in the strip (dirty draft
stashed invisibly), no preview semantics at all —
the italic label was painted for every clean file.
That is the biggest contained owed slice
(behaviors-r49 §5 multi-buffer tabs / preview-tab
semantics). PR detail is the whole pulls surface,
Notes page a gallery, artifact webview substrate,
dock resize per-thread width + shared-width pref +
geometry — each larger than one lane here.

Landed:

- `Dock::file_tabs` (strip order) + `preview_file`:
  one chip per open file at the `Tab::File` strip
  slot, basename label, per-file dirty dot, preview
  chip italic until dirty, active chip = shown file,
  underline counts chips. Seeded editor scene is the
  single preview webhook.rs chip, paint unchanged.
- `open_file_mode`: preview open replaces the clean
  preview tab in place (dirty preview never replaced,
  new tab becomes preview); kept open adds beside
  the preview; reopening focuses instead of
  duplicating; kept reopen of the preview promotes
  it. Explorer single click is now the preview open;
  artifact Preview / kept opens stay kept.
- `switch_file`: chip press / neighbour switch
  stashes the outgoing dirty buffer and restores
  the target's draft at once (re-read reconciles).
- `close_file` per chip (v1 `closeTab` on a `file:`
  tab): save in flight keeps the tab (was: closed
  and settled into the stash — test updated to v1),
  dirty inactive file switches to it and raises the
  close-dirty bar, clean close shows the neighbour
  at its index, last file drops the File slot.
  Discard / save-and-close / gone-close remove just
  that file; reopen-tab restores a closed file as
  kept. Context switch clears tabs + preview.

Proof: new test mirrors v1 `store.test.ts` preview
cases (replace clean preview, dirty preview kept,
kept beside, refocus no duplicate, promote on kept
reopen) plus neighbour/dirty-inactive/last close;
save-settle test retimed to saving-close-waits.
Gate: fmt clean locally; local cargo test could not
run (workspace disk quota + 512M /tmp under the
12-lane swarm, rustc IO failure) — CI on push is
the record, as r51/r52.

Seeded scenes paint the single preview chip exactly
as before, so seeded paint is unchanged by
construction; no Δ8 movement claimed, dock 95.1386 /
editor-dark 94.28 stands (dock parity lane separate).

Owed still (behaviors-r49 §5): double-click pin +
Explorer Open-in-new-tab (no click-count / row-menu
substrate), tab drag reorder + tab menu, per-thread
tab persistence, rich-markdown/binary diff previews,
find-match row lighting in split, commit-history
picker, dock resize, PR detail, artifact webview,
Notes page, copy menus tail.

Not release-ready: unsigned, no device test.
