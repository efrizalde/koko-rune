# r89 settings: About update track

Gap (verified vs v1 pin `4dcaca7`,
`apps/gpuix/src/settings/About.tsx` `UpdateTrackRow` +
`controls.tsx` `Row`): the port painted About > Update
track as a select trigger whose press toggled
Stable/Dev and patched immediately. v1 paints a kit
`Segmented` (Stable | Dev, `TRACK_OPTIONS`), picking
the current track is a no-op (`choose` returns early),
and the row carries a `status` line: on Dev,
"Switching back to Stable keeps this version until a
stable release is newer."; on Stable with a prerelease
build (`isDevBuild`, e.g. `0.21.0-dev.2`), "Koko stays
on <version> until a stable release is newer."

Port (`src/settings.rs` only): existing `segmented`
helper with the same key, `Settings::choose_update_track`
(same-pick no-op, else set + `patch("update_track", …)`),
`update_track_status(dev, version)` pure helper, and
`setting_row` split into a status-carrying inner
(v1 `Row` status: third secondary line, paddingTop 4
over the column gap). One test:
`update_track_segmented_pick_and_status`.

Still owed on this pane (not this lane): v1 row order
puts Update track second, before the daemon facts,
and the Daemon/Protocol/Host/Data descriptions are
the values themselves; the port's order/labels differ.
