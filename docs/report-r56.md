# Round 56 report — SKELETON (merge lane fills final numbers)

Written by r56 lane 12/12 (`feat/deliver-r56`, off
`origin/main` `bf2682a` r55 merges). Merge lane: replace
every `TODO(merge)` with measured values, delete this
banner, and do not quote a number whose pin is not named.

## State at lane time (2026-12-28)

- Judge/pin: koko `a29d4c6`
  (`a29d4c69c679027fd5a746fcc98b6c1097970745`, v0.5.2),
  pin = refs = bundled kokod. Re-verified still latest
  koko main in the r55 pin lane (`docs/pin-r55.md`);
  TODO(merge): re-verify latest koko main at merge time
  and name the result here — if it moved, the chase is
  pin + refs + bundled kokod together, and every number
  below must name its measured pin.
- koko-rune base: `origin/main` `bf2682a` (r55 merges on
  r54 `e59b61c`, merged code head before r55 `fff8dff`).
  TODO(merge): final merged head + per-lane merge list.
- Seeded parity (last measured, r54): 96.4077% mean /
  96.0904% per-image vs `a29d4c6` refs, 3.5923 / 3.9096
  behind, worst dock 95.1386 (editor-dark 94.28), find
  95.555, projects 95.67, best composer 98.015; residual
  is glyph phase/weight text AA, literal 100 unreachable.
  TODO(merge): r56 re-measure (mean / per-image / behind /
  worst / best, pin explicit) or state plainly that no
  re-measure was taken and why. r55 seeded capture scenes
  (worktree groups, Storage worktrees, Usage Profile,
  startup-failed, queued-tray) have no v1 refs yet — they
  are not in the 48-frame denominator; if refs were
  captured in r56, name the new denominator explicitly,
  never silently.

## r55 landed (already on `bf2682a`, for the record)

Update-run phases/retry/persistence, startup recovery
card + crash-offer announcer, dock rich-Markdown/binary
diff previews, Pals chat-apps NumberField/spinner/
`problemSentence` refusals, settings Projects select
popovers, tasks drag reorder + mouse pick, terminal
busy-guard/reduced-motion/find reading-row jump,
composer queued actions hide-at-rest + labelled Steer
pill, seeded new-surface capture scenes. Detail:
`docs/*-r55.md`; behaviors-left audit updated to this
state in `~/workspace/koko-rune-behaviors-left.md`
(outside repo, r56 lane 12).

## r56 landed

TODO(merge): per-lane slices with doc links, behavior
gaps closed vs still owed. Top gaps entering r56:
federation merged painting / MachinesFooter /
second-machine verification, Pals depth + ref frames,
settings cycle-on-press selects tail + window material /
icon artwork, composer queued tray sections/tails, dock
PR detail / Notes page / artifact webview / image diff,
seeded v1 refs for new `a29d4c6` surfaces.

## CI

- `bf2682a` CI run `52209501549` (push, 2026-12-28
  02:26:35Z): linux job FAILED — `cargo fmt --check` and
  clippy green, `cargo test --workspace` exit 101
  (02:29:44Z); windows job still in progress at lane
  time; zero artifacts. So r55 merged code was not
  CI-green at lane time and no windows artifact could be
  staged from it. TODO(merge): name the failing test(s),
  the fix, and the final merged-head CI run id + linux/
  windows conclusions. A red linux job blocks calling
  any r56 build green even if windows uploads.

## Windows zips (truth at lane time: STALE, r54 code)

On disk, re-verified byte-for-byte by r56 lane 12
(single-entry, `unzip -t` clean via zipfile test, PE MZ,
cert table empty = unsigned, SmartScreen may warn):

- `~/workspace/koko-rune-windows-single.zip`
  61,226,004 B, sha256
  `1701ae4c144279a49b5aea9887f5659611a99a7471d5686daa9fd7c5de8f41ce`
  — exactly one entry `koko-rune.exe` (156,739,584 B,
  PE32+), full bundled-kokod pin string
  `a29d4c69c679027fd5a746fcc98b6c1097970745` present in
  exe bytes, old `7d6028d` pin string absent.
- `~/workspace/koko-rune-windows-installer.zip`
  65,740,649 B, sha256
  `4ca430a627ac4740dfa724f83c24c0622653600c0dc6dbc74b69a667cfecf600`
  — exactly one entry `koko-rune-setup.exe`
  (66,273,739 B, PE32), per-user Inno Setup, no admin;
  payload compressed so pin string is not plain in the
  setup exe (bundled kokod `a29d4c6` per CI build).

Build head inside both: `fff8dff` (r54 merged code, green
windows CI run `52189975954`) — NOT `bf2682a`, no r55/r56
code inside. Double-click, bundled kokod `a29d4c6`
auto-started, own `%LOCALAPPDATA%\KokoRune` data/port/
token, v1 `~/.koko` never read.

TODO(merge): once merged-head CI is green on windows,
download the `koko-windows` artifact, refresh both zips
above, and replace this section with the new build head,
run id, artifact id/size, both zip sizes + sha256,
single-entry names/sizes, bundled kokod pin verified in
the single exe, unsigned stated. Until then the honest
line to Grope is: zips are r54 code, refresh owed.

## Owed / not release-ready

Unsigned (signing is Grope's cert decision), no Grope
Windows device test yet (scroll retest still pending) —
not release-ready, and no parity number changes that.
TODO(merge): final owed list + next-round top gaps.
