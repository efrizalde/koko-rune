# r67 preview: ZIP archive listing + PDF delta (44e1640..4dcaca7)

v1 commits ported: e1a7eb3 (daemon feat list ZIP entries), 7b9994c
(only ZIP containers the pane shows), 58ff7c5 (ZIP64 entry sizes,
neutralized entry names), d02a7f3 (restore archive open action +
long-name handling), c1698c7 (clear archive listing review holds),
811d492 (wrap archive summary, keep entry file names), 49be07a
(remember permanently missing PDF attachment).

## Ported

- No new RPC: the listing rides `files.read` as `archive`
  (`ArchiveListing { entries, total_entries, truncated }`,
  `ArchiveEntry { name, size, compressed_size, directory,
  encrypted }`). The bundled kokod at the chased pin produces it;
  daemon-side bounds (500 entries, 4 MiB directory, 512-char names,
  ZIP64 sizes, control/bidi neutralization, zip/jar/war/ear gate)
  are daemon behavior, not reimplemented in the client.
- `src/dock_rpc.rs`: `ArchiveEntry`/`ArchiveListing` types,
  `FileData.archive`, `parse_archive` in `parse_file`.
- `src/dock.rs`: binary pane shows `ArchiveListingView` when
  `binary && archive && is_zip_container(path)`:
  - summary header wraps (never truncates): `N entry/entries ·
    SIZE · nothing has been unpacked`, or `Showing first X of Y
    entries · …` when truncated; counts thousands-grouped.
  - entry rows min-height 24, padding 12; directory names dimmed;
    empty name shows `Unnamed entry`; long names middle-truncate
    (`middle_truncate_name`, v1 algorithm) to a pane-width budget
    `max(24, floor((width - 24 - 72) / 6.4))`, keeping the final
    segment/extension.
  - meta: directory → `locked` only when encrypted; file →
    size label plus `· locked` when encrypted.
  - empty archive: `This archive is empty`.
- `binary_file_note`: ZIP containers say `Koko could not list this
  archive, …`; other archives keep `Koko does not preview archives
  yet, …`. `file_size_label` units extended KB..PB (3 TB case).
- Tests: v1 `previewFiles.test.ts` cases (could-not-list vs
  does-not-preview sets, 3 TB, middle-truncate), summary/meta/
  grouping, `parse_file` archive shape incl. ZIP64-size entry.

## Blocked / not ported, exactly

- PDF missing-attachment remembering (49be07a): Rune has no PDF
  preview surface at all — no `PdfPreview`, no `threads.pdfs.get`
  call anywhere in `src/`, and the shared negative cache it keys
  into is the negcache lane's surface. Nothing to attach the
  remembering to until a PDF pane exists; not faked.
- Archive open action: v1 final state (c1698c7) shows `Open
  outside Koko` only on the unreadable-archive note, not in the
  listing header (listed archives open from the file menu). Rune
  has no outside-open arm yet (pre-existing owed piece, named in
  the binary pane comment), so neither button exists here yet.
- Entry-name hover tooltip (v1 `Tip` with `breakablePath`, align
  start): no tooltip substrate in the dock; middle truncation
  keeps the file name visible, full name not hoverable.
- Empty-archive archive glyph (`N.archive`): Rune's binary pane
  paints no DockEmpty glyph yet; title only.
- Wrap-lines menu disabled for binary files (c1698c7): Rune's
  file pane has no Wrap lines menu item to disable.
