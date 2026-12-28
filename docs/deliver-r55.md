# Round55 deliver — zips re-verified vs `a29d4c6`

Lane `feat/deliver-r55`, base `origin/main`
`e59b61c` (r54 merged + report, docs-only head on
merged code head `fff8dff`). Judge/pin: koko main
re-verified 2026-12-28 still
`a29d4c69c679027fd5a746fcc98b6c1097970745` (v0.5.2);
pin = refs = bundled kokod = `a29d4c6`. Parity
96.4077% mean / 96.0904% per-image vs `a29d4c6`
refs (3.5923 / 3.9096 behind, worst dock 95.1386,
best composer 98.0150; text-AA floor, literal 100
unreachable) — unchanged, no re-measure this lane.

## CI

- `e59b61c` CI run `52197765181`: in progress at
  lane time (docs-only head; windows job not yet
  green, no artifact taken from it).
- Newest green windows CI: run `52189975954` on
  merged code head `fff8dff`, completed success
  (linux + windows incl. bundled kokod built from
  pin `a29d4c6`, daemon smoke
  `kokod_pin=a29d4c69c679027fd5a746fcc98b6c1097970745`,
  silent install/uninstall, no-JS/TS/Python gate;
  per `docs/report-r54.md`).

## Windows zips refreshed

`koko-windows` artifact (id `18011130836`,
126,882,994 B) re-downloaded from run
`52189975954` and copied byte-identical over:

- `~/workspace/koko-rune-windows-single.zip`
  61,226,004 B, sha256
  `1701ae4c144279a49b5aea9887f5659611a99a7471d5686daa9fd7c5de8f41ce`
  — exactly one entry `koko-rune.exe`
  (156,739,584 B), `unzip -t` clean, PE MZ
  (PE32+), cert table empty (unsigned,
  SmartScreen expected), full pin string
  `a29d4c69c679027fd5a746fcc98b6c1097970745`
  present in exe bytes, old `7d6028d` pin string
  absent. Double-click, bundled kokod `a29d4c6`
  auto-started, own KokoRune data/port/token,
  v1 `~/.koko` never read.
- `~/workspace/koko-rune-windows-installer.zip`
  65,740,649 B, sha256
  `4ca430a627ac4740dfa724f83c24c0622653600c0dc6dbc74b69a667cfecf600`
  — exactly one entry `koko-rune-setup.exe`
  (66,273,739 B), `unzip -t` clean, PE MZ,
  cert table empty (unsigned), per-user Inno
  Setup, no admin; payload compressed so pin
  string is not plain in setup exe (bundled
  kokod `a29d4c6` per CI build above).

Byte-identical to the r54 refresh (same run, same
hashes) — re-downloaded and re-verified this lane
rather than trusting the files on disk. Build head
named honestly: `fff8dff`; `e59b61c` on top is
docs-only and its CI was still in progress.

## Behaviors-left audit

`~/workspace/koko-rune-behaviors-left.md` updated
from r52/`7d6028d` to r54 merged/`a29d4c6`:
landed r53 (ActiveHours, NetworkIntro host,
multi-buffer tabs, AvatarPicker preview/disc/drop,
Threads/Notes selects, image viewer, space
attention dots, terminal scrollback cap, find/
projects parity) and r54 (pin/refs/bundled chase
to `a29d4c6`, skill insert-as-text + skill list,
message-pin spoken, Storage worktrees, sidebar
worktree groups, Usage Profile, 0.5.2
WhatsNew/StyleScene, notes/fix-popover spoken)
folded in and removed from the owed lists; zip
section now names the `fff8dff`/`a29d4c6` hashes
above. Remaining concentrated gaps unchanged in
kind: federation merged painting + borrow
handoff, cycle-on-press selects tail, toast
motion/actions, dialog kinds fork/move/folders +
update-surface host, Pals depth/ref frames, dock
diff-tab depth + notes page, seeded scenes/refs
for new `a29d4c6` surfaces, device verification.

Not release-ready: unsigned, no Grope Windows
device test (scroll verdict still pending).
