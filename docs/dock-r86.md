# Round 86 dock: Linux login-shell PATH for editor detection

Lane `feat/r86-dock`, base `5829d3a`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r85.md`
owed list ("Linux login-shell PATH refresh for editor
detection"), v1 source at `4dcaca7` read as text via gh
api (`apps/gpuix/src/dock/editors.ts` `linuxDirs` /
`installedEditors`, `apps/gpuix/src/platform/os.ts`
`pathPlan` / `loginShellPath`).

## Gap

v1 on Linux searches, in order, the login shell's PATH
folders, then the `pathPlan` fallback (`~/.local/bin`,
`~/.cargo/bin`, `~/.bun/bin`,
`/home/linuxbrew/.linuxbrew/bin`, `/snap/bin`,
`/usr/local/bin`), then the inherited PATH, duplicates
dropped. The first answer comes from the fallback
alone; once `$SHELL -ilc` replies with its PATH (5s
timeout, inherited folders on any failure) the list is
re-detected and listeners repaint, so a desktop-launched
app with a thin PATH still offers editors a shell
profile adds. The port probed the inherited PATH plus
`~/.local/bin` and `/snap/bin` once per launch and
never refreshed, so such editors were missing from the
Open-in menu, the open-in chord, and onboarding.

## Landed

- `src/editors.rs`: `linux_dirs` mirrors v1's order
  and dedup; `parse_login_path` mirrors the settle
  (trim, split, drop empties, inherited on empty);
  `login_shell_dirs` asks `$SHELL -ilc` for `$PATH`
  with v1's 5s kill deadline and inherited fallback
  (no shell, missing shell, spawn failure, timeout,
  or non-zero exit).
- `src/editors.rs`: `installed_editors` now returns a
  cloned list from a lock; on Linux the first call
  spawns the one-shot refresh thread and the refreshed
  detection replaces the cached list, so the next
  paint (menu, chord, onboarding) reads it. macOS and
  Windows detection are unchanged.
- Callers (`src/dock.rs`, `src/onboarding.rs`) borrow
  the cloned list; no paint or behaviour change there.
- Test: `linux_dirs_login_first_then_fallback_then_inherited`
  (order, dedup, inherited split, login parse/fallback,
  no-shell fallback).

Deviation, named: v1 notifies listeners so an
already-open panel repaints the moment the shell
answers; the port has no editor listener substrate, so
the refreshed list lands on the next paint instead.

Seeded scenes never probe editors, so no parity number
vs `4dcaca7` is claimed from this lane.

## Owed still (named, not started)

- Tooltip align-start (v1 `Tip align="start"`): Rune
  `help` exposes side only at the pinned rev.
- Send-to row with its sendTo icon (needs the
  machines list and `files.send` in the dock; v1
  renders nothing with a single machine), and the
  remote-file download before open/reveal/copy with
  the remote menus.
- A real multi-language syntax document (v1 parses
  per language on a worker; the port's `highlight` is
  the Rust-shaped tiny tint).
- Remote-machine guard on the open-in chord/menu
  group (the port's dock reads the local project, so
  no remote absolute path reaches it yet).
- The PDF preview itself.
- Header "Restored draft" label and the kept-draft
  store behind it; editor gutter numbers over
  wrapped rows.
- Tab menu Duplicate/Mute and Open in main, dock
  resize/shared width, tab drag reorder,
  pointer-anchored tab menu, group label in the
  files header (needs the group/member total the
  dock lacks; changed repos alone would misstate
  "2 of 3 repos" as "2 repos"). Content-search
  spoken line is already landed
  (`content_search_spoken`), so it leaves this list.

Gate: `cargo fmt` clean on the touched files;
targeted test result in the lane report. CI on push
is the full compile/clippy/test gate; no CI-green
claim here. Not release-ready: unsigned, no device
test.
