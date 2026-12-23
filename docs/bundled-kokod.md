# Bundled kokod (R5)

Koko Rune is a different app from koko v1. It ships its own
`kokod`, auto-starts it on launch, and keeps its own identity,
data dir, port, and token. Double-click just works: no
external daemon, no terminal, no env vars. A running v1
(`~/.koko`, port 4173) is never touched and never clashes.

## Route chosen: embedded sidecar, not library embedding

`koko-daemon` is a library (`koko_daemon::run()` parses the
process argv itself), but embedding it in the shell would drag
its whole tree (tokio/axum/rusqlite/aws-lc/…) into the UI
binary, fight over argv, and give no shutdown handle. The
sidecar is smaller and honest: v1's own desktop bootstrap
handshake already exists for exactly this.

- Source: `efrizalde/koko` pinned
  `141fec47af1b226aa64c808a1e138780c3ef9de5` (v0.4.2),
  package `koko`, bin `kokod`
  (`crates/koko/src/bin/kokod.rs` → `koko_daemon::run()`),
  built in Windows CI with this repo's Rust 1.100.1
  (v1 pins 1.99.1; its rust-version floor is 1.89).
- `build.rs` stages the binary from `KOKOD_BUNDLE_PATH`;
  `src/bundle.rs` embeds it via `include_bytes!`. A
  set-but-missing path fails the build — a packaged build
  never silently ships daemon-less. Dev builds embed an
  empty payload and fail honestly (see below).
- Single-exe zip (`koko-windows-single.zip`, name kept):
  `koko-rune.exe` alone, payload inside.
- Installer zip (`koko-windows-installer.zip`, name kept):
  `koko-rune-setup.exe` installs `koko-rune.exe` plus a
  sibling `kokod.exe` under
  `%LOCALAPPDATA%\Programs\KokoRune` (own Inno `AppId`,
  per-user, no admin, unsigned — SmartScreen may warn).
  The sibling is preferred when present; the embedded
  payload is the fallback.

## Launch behaviour (`src/bundle.rs::ensure`)

1. Remote override wins: `KOKO_URL` + `KOKO_TOKEN` both set
   → nothing spawned, client dials that daemon (existing
   discovery semantics; a lone half falls through to local).
2. Reuse: if our data dir publishes `daemon.port` +
   `daemon.token` and a WS `daemon.info` probe (Bearer
   token, protocol version checked) answers, that daemon is
   ours already — reuse it, spawn no rival, leave it running
   on exit.
3. Spawn: sibling `kokod.exe` (or `KOKO_RUNE_KOKOD` dev
   override), else extract the embedded payload to
   `%LOCALAPPDATA%\KokoRune\bin\kokod-<len>-<hash>.exe`
   (content-named, so upgrades extract beside a running old
   binary instead of overwriting it), then spawn:
   `kokod --port 0 --bind 127.0.0.1 --data-dir
   %LOCALAPPDATA%\KokoRune\data --desktop-startup-id <id>`,
   no console window, output to `KokoRune\daemon.log`,
   v1-flavoured `KOKO_PORT`/`KOKO_BIND`/`KOKO_DATA_DIR`/
   `KOKO_ADVERTISE_URL` stripped from the child env.
   - Port 0 = OS-chosen free port, never 4173 by
     construction of the request; the daemon publishes the
     real port in `data\daemon.port`/`daemon.listen`.
     `--desktop-startup-id` marks it desktop-managed in v1
     terms: it persists `data\desktop.port` (stable port
     across restarts, fresh port if that one is taken) and
     never self-updates/replaces the binary we shipped.
   - Token: generated and persisted by kokod itself in
     `data\daemon.token` — our token, not v1's.
   - Health wait: poll endpoint files + `daemon.info`
     probe up to 30s; early child exit or timeout is an
     error naming `daemon.log`, and the UI still opens on
     its unavailable surface.
4. Exit: the guard held across `rune::run` kills a daemon
   we spawned. Seeded `--snap` runs never spawn anything.

`KOKO_RUNE_HOME` overrides the app root (CI isolation).
Non-Windows roots: `~/Library/Application Support/KokoRune`
(macOS), `$XDG_DATA_HOME/KokoRune` or
`~/.local/share/KokoRune` (Linux); data under `<root>/data`
everywhere. Client discovery (`src/daemon.rs`) reads the
same data dir; `~/.koko` is no longer consulted at all.

## Proof

- `koko-rune.exe --check-bundle`: ensure + health, drop
  (kills spawned), ensure again (restart/reuse), prints
  `mode=`, `data_dir=`, `port=`, `protocol_version=`,
  `payload_bytes=`. Windows CI runs it for: single exe alone
  in an empty dir (asserts `spawned-embedded`, extracted
  `bin\kokod-*.exe`, own `daemon.token`, port ≠ 4173, data
  dir under the isolated `KOKO_RUNE_HOME`), sibling layout
  (`spawned-sidecar`), and the silent-installed app; then
  silent uninstall asserts both exes are gone.
- Linux CI: dev build `--check-bundle` must fail (no fake
  daemon); unit tests cover identity paths, remote-pair
  rule, extraction naming/idempotence, and spawn/health/
  reuse/kill against a fake kokod.

## Leftovers, honestly

- Kill on exit is abrupt (`TerminateProcess` on Windows).
  kokod's SQLite/WAL store recovers on next start (same as
  a v1 crash), but a graceful RPC shutdown is still owed.
- Uninstall removes the program dir; user data under
  `%LOCALAPPDATA%\KokoRune` (db, token, extracted bin, log)
  stays, like most per-user apps. No data-dir cleanup yet.
- Unsigned exe/installer; SmartScreen may warn. Signing is
  Grope's cert decision.
- Payload roughly doubles the single exe (shell + kokod).
  No compression of the embedded payload yet.
- The daemon's own background workers (updates check,
  login-service item) run with v1 defaults inside our data
  dir; desktop-managed mode stops self-replacement, but
  "keep reachable" login registration, if a user enables it
  in settings, would point at our extracted/sibling kokod.
- No device test yet: CI proves spawn/health/install on a
  Windows runner, not Grope's machine.
