# r90 settings: About row order and fact rows

Gap (verified vs v1 pin `4dcaca7`,
`apps/gpuix/src/settings/About.tsx` `About`; the item
`docs/r89-settings.md` left owed): v1 order is Koko,
Update track, Daemon, Protocol, Host, Data, Setup
Again, and every fact row's description is the value
itself (app version; daemon version; protocol number;
`hostname · os arch`; data dir) with no trailing
value. The port put Daemon second and Update track
after the facts, invented descriptions ("App version
and update status.", "Bundled with the app…", "Wire
protocol…", "This computer.", "Where the daemon keeps
its data.") with the real value trailing right, and
hid Protocol/Host/Data until `daemon.info` landed.

Port (`src/settings.rs` only): `about_rows` now paints
v1 order; Koko's description is `APP_VERSION`;
`about_daemon_facts` returns the four facts in v1
order as descriptions, always painted, "…" standing
in for v1's loading skeleton until info lands. One
test: `about_daemon_facts_are_the_descriptions`.

Still owed on this pane (not this lane): v1's Koko row
carries the app-update action/status (`AppUpdateRow`:
Check for updates / Install …, status line) — the
port has no app-update machinery to wire it to; and
the daemon-facts error arm (`ProblemLine` + retry,
`-` when loaded-empty) needs a `daemon.info` error
state the port does not hold.
