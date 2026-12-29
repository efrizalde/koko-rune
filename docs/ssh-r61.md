# r61 SSH host-key trust (behaviors-r60 gap 7)

Base `feat/pin-fcd3d08` (`032b233`), v1 judge
`fcd3d085dfb9362fca12b9713cb0e4eb4f1eea8f` read as text
via `gh api contents`: `environments/hostKeys.ts`,
`environments/ssh.ts`, `environments/Dialogs.tsx`,
`shell/platform.ts` (`sshConfigLine`/`sshConfigHosts`/
`sshArguments`/`sshHostKeyStore`) + their tests.

## Audit first

Rune's probe ran `StrictHostKeyChecking=accept-new`:
first-seen keys were trusted silently and written into
the person's `~/.ssh/known_hosts` — trusts where v1
refuses and asks. Now strict everywhere.

## Ported

- `src/ssh_host_keys.rs` (v1 `hostKeys.ts`): strict
  arguments (own store + system lists as
  `GlobalKnownHostsFile`, `UpdateHostKeys=no`, never
  `accept-new`); refusal recognition; verbose no-sign-in
  inspect (`LogLevel=DEBUG1`, all auth off, no
  multiplexing) reading offered type/fingerprint,
  unknown/changed/revoked, recorded keys with
  Koko-vs-yours source deduped by fingerprint; trust
  re-asks with `accept-new` into a temp file and records
  only on fingerprint match (different key saves
  nothing, named); store replace-only host+type keeping
  comments/markers/other entries, hashed-name match
  (HMAC-SHA1), lock file with 30s stale expiry, atomic
  rename, 0600. Missing store empty, unreadable named.
  Fingerprints `SHA256:` base64-no-pad (ring, already in
  tree via rustls; direct dep named).
- Question UI in the SSH-add dialog (v1
  `HostKeyQuestion`): first-connection / changed /
  revoked cards with v1 copy, recorded + offered
  fingerprints mono, Cancel / Trust and connect / Trust
  the new key (destructive when changed), revoked offers
  no choice. Setup disabled while a question shows
  (paint + submit refusal); editing/picking the target
  drops the question; trust records then re-runs the
  connect step as one busy spell.
- ssh_config Include walk (v1 `readSshConfigHosts` +
  `sshConfigLine`): quoted values, `Key=value`, comments,
  several files per line, `~`, relative to `~/.ssh`
  (`/etc/ssh` for the system file), globs in any segment
  sorted, hidden skipped, depth 16, cycles once, unread
  includes named in the v1 hint. Host aliases now use the
  real line parser (`Host = "quoted"` counts).
- Failure copy (v1 `explain` whole): never-connected
  (`{host} port {port} never answered…firewall or
  security group…`), refused-on-port, banner stall,
  closed-before-SSH, Windows-shell, permission,
  resolve, revoked/changed/not-trusted split (was one
  changed line telling the person to edit known_hosts),
  unreachable, 255/last-line/signal arms.

## Deviations / owed

- Store is `KokoRune/ssh_known_hosts` in our own app
  root (v1: its desktop config dir) — the bundled-kokod
  identity split; `KOKO_SSH_KNOWN_HOSTS`/`KOKO_SSH`/
  `KOKO_SSH_CONFIG` env names kept from v1.
- Connect step only, as before: install/start/pair
  bootstrap legs still owed and named on success, so
  trust-then-reconnect re-runs the probe, not full
  setup. Tunnel keeper does not exist yet; when it
  lands it must reuse `ssh_arguments`.
- No abort/cancel of an in-flight probe (dialog stays
  busy-locked, as before); v1 aborts on unmount.
- Seeded scenes unchanged (dialog not seeded); no
  parity claimed. Not release-ready: unsigned, no
  device test, no live SSH host tested.
