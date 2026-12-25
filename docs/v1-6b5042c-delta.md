# v1 delta `3a8730e` -> `6b5042c` (v0.5.0)

Audited 2026-12-26 via GitHub compare API + per-file
protocol reads:
`3a8730e9bbb70a4644c31d86534159748ba04df5` (v0.4.6) ->
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (koko main,
merge PR #1871, 0.5.0 release bump; re-verified main at
lane start 2026-12-26). 305 commits, 492 files
(+50565/-2099), no files removed. The bulk is Koko Pals
(#1859, stacked group/chat-app/transfer/learning lanes)
plus ~90 small desktop/daemon/mobile PRs (#1782-#1871).
Bundled kokod pin and refs capture target move to
6b5042c together in this lane (`src/bundle.rs`
`KOKOD_PIN`, `.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`, five `refs-*.yml` +
`tools/refs/` harness, trigger branch
`feat/pin-6b5042c`, cache `refs-addon-6b5042c-v1`,
`reference-6b5042c/` dirs). Seed version strings move
0.4.6 -> 0.5.0 (`xtask/src/seed.rs`). Parity vs
`3a8730e` refs is now stale-pin; no number in this lane
is vs 6b5042c until capture lands and is re-measured
(`docs/refs-6b5042c.md`).

## Daemon protocol compat: no breaks found

Checked `crates/koko-protocol/src/*.rs` at both revs
(text diff via contents API):

- `PROTOCOL_VERSION` stays 1 both sides; the client's
  `daemon.info` gate (`src/daemon.rs`, `src/bundle.rs`)
  needs no change. `crates/koko/src/bin/kokod.rs` and
  the `--desktop-startup-id` bootstrap still exist.
- `methods.rs`, `model.rs`, `event.rs`: purely
  additive (0 removed lines). New params/fields are
  `#[serde(default, skip_serializing_if)]` (e.g. git
  commit-message `include_unstaged`, GitLab
  `external_url`, turn `interaction_mode`, settle
  `archive_settled_after`/`older_after`/
  `clean_on_settle`), so existing client payloads stay
  valid and new result fields are ignorable.
- Remaining protocol files unchanged except: `rpc.rs`
  parse-error string no longer echoes the supplied
  jsonrpc version, `fork.rs` doc comment (side chats
  now default `supervised` daemon-side), `process.rs`
  spawn-env strip hardening, `move_thread.rs`/
  `network.rs` small additions. No method renamed or
  removed, no new required field on any RPC the client
  calls. No client fix needed in this lane.

## Owed: Pals RPCs (daemon half rides the pin)

44 new methods, none called by the client yet, UI not
ported in this lane: `pals.list/get/create/update/
set_flags/lifecycle/duplicate/delete/open/versions`,
`pals.avatar.get/set`, `pals.groups.*` (list/create/
update/delete/messages/send/continue/stop/plan.act/
plan.edit), `pals.drafts.create`, `pals.learning.
get/set/run`, `pals.packages.export/inspect/install/
update`, `pals.move`, `pals.channels.list/create/
update/delete/test/set_secrets`, `memory.scopes/list/
read/search/update/delete/clear`, `peer.pals.adopt`.
Desktop Pals surface (sidebar grid, Pal chat/detail,
groups, onboarding, settings Memory row) is a whole
new surface owed as its own lanes; refs capture at
6b5042c will show it in sidebar scenes.

## Desktop-visible, owed (not ported in this lane)

- Interaction modes: Plan/Debug pick for a new chat
  (#1800), one sent turn (#1838), history kept (#1852).
- Bindable keys join: sidebar undo (#1798), dock
  toggle (#1812), thread panel toggle (#1835),
  Settings shortcut (#1846); composer edit menu
  (#1802); prompt/thread link copy (#1795).
- Notes: author in list/dock (#1821/#1840), section
  counts (#1840), bounded code excerpts (#1807),
  whole-message save anchor (#1791).
- Side chats archive with parent (#1799), default
  supervised (#1834), discard unused on close (#1848).
- Settle: archive after chosen time (#1830), clean
  build output (#1806), per-project auto-settle
  (#1845). Snooze restore on archive undo (#1832),
  OS reminder on snooze end (#1842).
- Grok Build provider, shown as one with Cursor
  (#1863). New project: pick several folders (#1822).
  Palette speaks search result count (#1844). Diff
  comment side switch from keyboard (#1797). Pulls:
  followed polling stops after GitHub refusal (#1804),
  GitLab job external link (#1829). Onboarding
  fullscreen polish (#1789), scan overlap fix.

## Daemon-only / mobile-only

Daemon fixes ride the kokod pin (settings flush,
unknown event-kind skip, group-sync, watchdog silent
turn, spawn-env strip, ws/http error echo, worktree
removal atomicity, provider server lifetime, task
child reconcile). Mobile-only changes (Pals screens,
compare siblings, quote part, snooze toast, security
package checks) have no desktop surface: skip.
