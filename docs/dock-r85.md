# Round 85 dock: Archive entry hover tooltip

Lane `feat/r85-dock`, base `6a8738a`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r84.md`
owed list ("Archive entry visual hover tooltip"), v1
source at `4dcaca7` read as text via gh api
(`apps/gpuix/src/dock/Explorer.tsx`
`ArchiveListingView`, `apps/gpuix/src/dock/previewFiles.ts`
`breakablePath`, `apps/gpuix/src/nav/overlay.tsx` `Tip`).

## Gap

v1 wraps each archive entry name (only the name, not
the size/locked meta) in a top `Tip` carrying
`breakablePath(shownName)`: the full name with a
zero-width space after each slash and hyphen, so the
wrapped tooltip breaks there before mid-word. It shows
even when the name is not middle-truncated. The port
painted no tooltip; the row's accessible label carried
the full name, but a sighted hover got nothing. The
stale comment claimed no Rune substrate, yet the
find-bar toggles already paint v1 `Tip`s through Rune
`help` + `help_side`.

## Landed

- `src/dock.rs`: `breakable_path` mirrors v1 exactly
  (ZWSP after `/` and `-`, nothing else touched).
- `src/dock.rs`: the archive entry name label carries
  `.help(breakable_path(shown_name))` with
  `help_side(Top)`, matching v1's name-only trigger and
  default top side. The row's accessible label still
  carries the plain full name.
- Test: `breakable_path` cases added to
  `archive_listing_summary_meta_and_middle_truncation`
  (slash/hyphen breaks, trailing slash, untouched
  "Unnamed entry").

Seeded scenes keep no archive hover open, so no parity
number vs `4dcaca7` is claimed from this lane.

## Owed still (named, not started)

- Tooltip align-start (v1 `Tip align="start"` lines the
  tooltip up with the name's start edge): Rune `help`
  exposes side only, no align knob at the pinned rev,
  so Rune anchors its own way.
- Send-to row with its sendTo icon (needs the
  machines list and `files.send` in the dock; v1
  renders nothing with a single machine), and the
  remote-file download before open/reveal/copy with
  the remote menus.
- A real multi-language syntax document (v1 parses
  per language on a worker; the port's `highlight` is
  the Rust-shaped tiny tint the seeded/read-only rows
  already use, so live and read-only now agree with
  each other, not yet with v1 on non-Rust files).
- Linux login-shell PATH refresh for editor
  detection; remote-machine guard on the open-in
  chord/menu group.
- The PDF preview itself.
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Tab menu Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, content-search spoken
  line (no content-search mode yet), group label in
  the files header (r72-r84 lists, otherwise
  unchanged).

Gate: `cargo fmt` clean on the touched file; targeted
test result in the lane report. CI on push is the full
compile/clippy/test gate; no CI-green claim here. Not
release-ready: unsigned, no device test.
