# Report: koko-rune `9a394c9` windows deliver — round 14

Round-14 deliver lane, 2026-12-24. First green CI
at or after `9a394c9` is run 51522429421
(`9a394c99ea066091e768a4c7ab8416a096ccec9c`),
completed success, linux + windows both green
(linux 2026-12-24T05:59:31–06:02:05Z, windows
05:59:28–06:50:06Z). No new parity mean is claimed
in this lane; the round-13 exact mean below stays
the last measured number, vs the 49fe014 refs only,
never as vs-latest (koko main had moved to d80a6a2;
the pin chase was in flight in another lane).

Windows zips refreshed from `9a394c9` itself
(`koko-windows` artifact, CI 51522429421 success),
verified byte-identical to the artifact download,
single-entry, `unzip -t` clean both:
`~/workspace/koko-rune-windows-single.zip`
53,905,250 B sha256
`c386864522ad4449d7e9dde12e3265df8c1e067a9ca50a18fce54d836832a42a`
(exactly `koko-rune.exe`, 136,783,872 B,
double-click, bundled kokod 49fe014 embedded, own
KokoRune data/port/token, v1 `~/.koko` never read);
`~/workspace/koko-rune-windows-installer.zip`
58,554,632 B sha256
`80d9e8b505a1bf84afc67f91b590646c9714babd8fe80aae4d227d0d41389f6b`
(exactly `koko-rune-setup.exe`, 59,089,204 B,
per-user, no admin). These supersede the round-13
`9a5be28` zips and carry the owed multi-machine
account merge. Bundled kokod is still 49fe014 —
the pin chase to d80a6a2 was in flight in another
lane and is not in these zips. Unsigned,
SmartScreen may warn (More info → Run anyway);
Grope device test still zero — not release-ready,
and no release-ready claim without that device test.

---

# Report: koko-rune `9a5be28` vs v1 refs `49fe014` (0.4.3) — round 13

Round-13 pin+deliver lane, 2026-12-24. Pin chase:
at run start (12:02 WIB) koko main via the GitHub
API was still exactly `49fe014` (0.4.3); at run end
it had moved — latest koko main is now
`d80a6a22e8060f4bd1df13ad270eecd82406d10b`
(merge PR #1705, 2026-12-24T05:52:14Z), 72 commits
/ 229 files ahead of 49fe014. So every number below
is measured against the 49fe014 refs, which are no
longer latest main — do not quote them as
vs-latest. Delta audit + refs/kokod/harness bump to
d80a6a2 is owed next, before any newer mean is
quoted.

Measured build: merged main `9a5be28` (round-12
dock history/editor + terminal/find/projects +
parity sweep12 merges). CI 51514117342 completed
success, linux + windows both green (linux
2026-12-24T05:02:32–05:05:14Z, windows
05:02:18–05:52:47Z). Snaps artifact (69 PNGs)
copied to `parity/*.png`: 62 tracked names
byte-identical to the artifact, 60 changed vs
`0a4badf`, 7 untracked snap names not added, as
before. Eye-checked sidebar-selected light (vs
ref), picker-open light, dock-editor dark: v1-like,
no clipping or breakage; dock editor/history text
AA remains the tell.

Exact mean, all 48 frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`
vs the `9a5be28` CI snaps, `xtask compare` Δ8
whole-frame 1280x820, per-frame 2dp, means from
those: **18-surface mean 95.9833%** (95.98,
**4.0167 behind**), up from 95.9492 at `0a4badf`
on the same refs; **per-image mean 95.5171%**
(95.52, 4.4829 behind), up from 95.4646. Exact vs
49fe014 refs only — koko main has since moved to
d80a6a2 (above). Literal 100.00% is not reachable
(text AA/LCD fringe vs v1); residual is that fringe
plus brand glyphs.

Per-surface (light/dark, mean): composer
97.52/97.39 (97.46), sidebar 97.51/97.38 (97.45),
settings-agents 97.09/96.90 (97.00), tasks
97.03/96.88 (96.96), settings-accounts 96.89/96.83
(96.86), schedules 96.87/96.64 (96.76), onboarding
96.68/96.39 (96.54), machines 96.48/96.36 (96.42),
requests 96.28/96.12 (96.20), settings-appearance
96.09/95.95 (96.02), palette 95.85/95.53 (95.69),
settings-general 95.54/95.39 (95.47), picker
95.44/95.27 (95.36), transcript 95.25/95.05
(95.15), projects 94.92/94.75 (94.84), find
94.86/94.65 (94.76), terminal 94.80/94.58 (94.69),
dock 94.12 (7 tabs: files 95.09/94.82, notes
94.84/94.57, previews 94.41/94.18, pulls
94.27/94.05, changes 94.20/93.87, history
93.80/93.49, editor 93.21/92.86 worst tab;
editor-dark worst frame). Every surface at or above
`0a4badf` (onboarding flat).

Windows zips refreshed from `9a5be28` itself
(`koko-windows` artifact, CI 51514117342 success,
linux + windows green), verified byte-identical to
the artifact download, single-entry, `unzip -t`
clean both: `~/workspace/koko-rune-windows-single.zip`
53,806,695 B sha256
`548d6a271b81ad7f5ed897060054e2ec3d1e703bfa24f46cd2bca46bdb62ea3a`
(exactly `koko-rune.exe`, 136,487,936 B,
double-click, bundled kokod 49fe014 embedded, own
KokoRune data/port/token, v1 `~/.koko` never read);
`~/workspace/koko-rune-windows-installer.zip`
58,501,830 B sha256
`812e822885557fbb1e21200bba669c868f166526d603c1f3a9714a54a827b150`
(exactly `koko-rune-setup.exe`, 59,036,413 B,
per-user, no admin). These supersede the round-12
`0a4badf` zips and carry the round-12 merges.
Bundled kokod is still 49fe014 — the d80a6a2 bump
is owed with the refs. Unsigned, SmartScreen may
warn (More info → Run anyway); Grope device test
still zero — not release-ready, and no
release-ready claim without that device test.

Owed, in order: (1) pin chase to d80a6a2 — audit
the 72-commit delta, re-capture refs, bump bundled
kokod + harness together, port the delta,
re-measure before quoting any mean as vs-latest;
(2) parity worst-first dock editor/history,
terminal, find, projects, transcript (text AA/LCD
fringe is the residual); (3) owed feature list in
`docs/handoff-opus.md`; (4) Grope Windows device
test, code signing (Grope's cert decision), signed
APK/mobile later.

---

# Report: koko-rune `0a4badf` vs v1 refs `49fe014` (0.4.3) — round 12 final

Round-12 pin+deliver lane (final), 2026-12-24. Pin chase
past 49fe014: koko main via `git ls-remote` and the
GitHub API is still exactly
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3,
merge PR #1673, 2026-12-23T17:09:43Z) — not past
it — so no refs/kokod bump owed or made; refs,
bundled kokod pin (`.github/workflows/ci.yml`) and
harness stay at 49fe014, which remains latest koko
main at write time. Re-chase the moment main moves
past 49fe014 with code: bump refs
(`parity/*/reference-<pin>/`), bundled kokod ref and
harness together, never quote a stale-pin mean as
latest.

Measured build: merged main `0a4badf` (round-11
account marks + parity sweep11 + dock history/editor
r11b merges). CI 51505406695 completed success,
linux + windows both green (linux
2026-12-24T04:01:36–04:04:24Z, windows
04:01:30–04:53:44Z). Snaps artifact (69 PNGs) copied
to `parity/*.png`: 62 tracked names byte-identical
to the artifact, 56 changed vs previous main, 7
untracked snap names not added, as before.
Eye-checked sidebar-selected light, picker-open
light, dock-editor dark: v1-like, no clipping or
breakage; dock editor/history text AA remains the
tell.

Exact mean, all 48 frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`
vs the `0a4badf` CI snaps, `xtask compare` Δ8
whole-frame 1280x820, per-frame 2dp, means from
those: **18-surface mean 95.9492%** (95.95,
**4.0508 behind**), up from 95.9246 at `77d76f3` on
the same refs; **per-image mean 95.4646%** (95.46,
4.5354 behind), up from 95.4429. Exact vs 49fe014 =
latest koko main at write time. Literal 100.00% is
not reachable (text AA/LCD fringe vs v1); residual
is that fringe plus brand glyphs.

Per-surface (light/dark, mean): composer
97.50/97.39 (97.44), sidebar 97.46/97.35 (97.41),
settings-agents 97.06/96.88 (96.97), tasks
97.02/96.87 (96.94), settings-accounts
96.86/96.81 (96.84), schedules 96.86/96.63
(96.74), onboarding 96.68/96.39 (96.54), machines
96.45/96.34 (96.40), requests 96.23/96.09 (96.16),
settings-appearance 96.06/95.92 (95.99), palette
95.80/95.49 (95.64), settings-general 95.52/95.37
(95.44), picker 95.42/95.26 (95.34), transcript
95.19/95.01 (95.10), projects 94.85/94.70 (94.78),
find 94.80/94.60 (94.70), terminal 94.75/94.54
(94.64), dock 94.01 (7 tabs: files 95.00/94.75,
notes 94.75/94.51, previews 94.33/94.11, pulls
94.09/93.89, changes 94.05/93.74, history
93.66/93.36, editor 93.12/92.79 worst tab;
editor-dark worst frame).

Windows zips refreshed from `0a4badf` itself
(`koko-windows` artifact, CI 51505406695 success,
linux + windows green), verified byte-identical to
the artifact download, single-entry, `unzip -t`
clean both: `~/workspace/koko-rune-windows-single.zip`
53,806,074 B sha256
`9106c1096a8afbdae3047c19e575c492d6a7afb929b9b55eaad5c4edddd14d25`
(exactly `koko-rune.exe`, 136,489,984 B, double-click,
bundled kokod 49fe014 embedded, own KokoRune
data/port/token, v1 `~/.koko` never read);
`~/workspace/koko-rune-windows-installer.zip`
58,495,437 B sha256
`573aae72c8daa598cff58f4222a193fd709c65758d6b0384cbab25953d787050`
(exactly `koko-rune-setup.exe`, 59,030,038 B,
per-user, no admin). These supersede the round-11
`89bfa60` zips and carry the round-11 merges.
Unsigned, SmartScreen may warn (More info → Run
anyway); Grope device test still zero — not
release-ready, and no release-ready claim without
that device test.

In flight at write time, NOT in `0a4badf` or these
zips: round-12 lanes `feat/dock-hist-editor-r12`,
`feat/term-find-proj-r12`, `feat/parity-sweep12`
(CI in progress). Their merges will move main past
`0a4badf`; re-measure + re-zip from the new main's
green CI before quoting a newer number.

Owed, in order: (1) merge/re-measure round-12 lanes,
zip refresh from that main; (2) re-chase pin if koko
main moves past 49fe014 (refs + bundled kokod +
harness bump); (3) parity worst-first dock
editor/history, terminal, find, projects,
transcript (text AA/LCD fringe is the residual);
(4) owed feature list in `docs/handoff-opus.md`;
(5) Grope Windows device test, code signing
(Grope's cert decision), signed APK/mobile later.

---

# Report: koko-rune `77d76f3` vs v1 refs `49fe014` (0.4.3) — round 11

Round-11 pin+deliver lane, 2026-12-24. Pin chase past
49fe014: koko main via `git ls-remote` and the GitHub
API is still exactly
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3,
merge PR #1673, 2026-12-23T17:09:43Z) — not past
it — so no refs/kokod bump owed or made; refs,
bundled kokod pin and harness stay at 49fe014, which
remains latest koko main at write time.

Measured build: merged main `77d76f3` (round-10
sweep10 + owed terminal/sign-in + round-11 dock
editor structural + owed staging/context-menu/SGR-
pixels merges). CI 51489506290: linux completed
success (02:13:54–02:16:02Z), snaps artifact (69
PNGs) copied to `parity/*.png` (62 tracked files
changed; 7 untracked snap names not added, as
before); windows job still in progress at write
time (started 02:13:51Z, prior windows jobs ~64
min) — windows-green for `77d76f3` itself is NOT
yet verified. Eye-checked sidebar-selected light,
picker-open light, dock-editor dark: v1-like, no
clipping or breakage; dock editor/history text AA
remains the tell.

Exact mean, all 48 frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`
vs the `77d76f3` CI snaps, `xtask compare` Δ8
whole-frame 1280x820, per-frame 2dp, means from
those: **18-surface mean 95.9246%** (95.92,
**4.0754 behind**), up from 95.8154 at `c7ba18e` on
the same refs; **per-image mean 95.4429%** (95.44,
4.5571 behind), up from 95.3421. Exact vs 49fe014 =
latest koko main at write time.

Per-surface (light/dark, mean): composer
97.50/97.38 (97.44), sidebar 97.46/97.35 (97.41),
settings-agents 97.06/96.88 (96.97), tasks
97.01/96.88 (96.95), settings-accounts
96.86/96.81 (96.84), schedules 96.76/96.53
(96.65), onboarding 96.68/96.39 (96.54), machines
96.45/96.34 (96.40), requests 96.12/95.98 (96.05),
settings-appearance 95.99/95.85 (95.92), palette
95.79/95.48 (95.64), settings-general 95.44/95.29
(95.37), picker 95.41/95.25 (95.33), transcript
95.19/95.01 (95.10), projects 94.85/94.70 (94.78),
find 94.80/94.60 (94.70), terminal 94.70/94.50
(94.60), dock 94.00 (7 tabs: files 95.00/94.75,
notes 94.75/94.50, previews 94.32/94.11, pulls
94.09/93.88, changes 94.03/93.72, history
93.60/93.33, editor 93.12/92.77 worst tab;
editor-dark worst frame).

Windows zips refreshed from the latest windows-green
ancestor of main, `89bfa60` (CI 51481958952 completed
success, linux + windows green, windows
01:23:42–02:27:53Z), verified byte-identical to the
artifact download, single-entry, `unzip -t` clean
both: `~/workspace/koko-rune-windows-single.zip`
53,679,085 B sha256
`5176a32fa980812d8f08d1a297b1d662c6e3a6d9c84731ad4a593edfc1f5c58e`
(exactly `koko-rune.exe`, 136,047,616 B);
`~/workspace/koko-rune-windows-installer.zip`
58,408,160 B sha256
`90424bfd2684d3972a044c7440ccafb43b40b0f7964f4023d0710f71dfe786d7`
(exactly `koko-rune-setup.exe`, 58,942,785 B).
Bundled kokod 49fe014, own KokoRune data/port/token.
These supersede the round-10 `c7ba18e` zips and the
interim on-disk build; they do not yet carry the
round-11 dock/owed merges (`77d76f3` windows pending).
Unsigned, SmartScreen may warn; Grope device test
still zero — not release-ready.

Owed, in order: (1) re-chase pin if koko main moves
past 49fe014 (refs + bundled kokod + harness bump);
(2) zip refresh from `77d76f3` (or later main) once
its windows job is green; (3) parity worst-first
dock editor/history, terminal, find, projects,
transcript; (4) device test, signing.

---

# Report: koko-rune `c7ba18e` vs v1 refs `49fe014` (0.4.3) \u2014 round 10

Round-10 pin+deliver lane, 2026-12-24. Pin chase past
49fe014: koko main via `git ls-remote` and the GitHub
API is still exactly
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3,
merge PR #1673, 2026-12-23T17:09:43Z) \u2014 not past
it \u2014 so no refs/kokod bump owed or made; refs,
bundled kokod pin and harness stay at 49fe014, which
remains latest koko main at write time.

Measured build: merged main `c7ba18e` (round-9
sweep9 + dock/projects/terminal structural +
pricing/quota dialogs + VT grid merges). CI
51461594559 completed success, linux + windows both
green (linux 2026-12-23T23:16:07\u201323:18:09Z, windows
23:16:04Z\u20132026-12-24T00:16:04Z). Snaps artifact
(69 PNGs) copied to `parity/*.png` (62 tracked
names, 48 tracked files changed; 7 untracked snap
names not added, 2 tracked transcript-top/work-dark
absent from the artifact left as-is). Eye-checked
sidebar-selected light, picker-open light,
dock-editor dark: v1-like, no clipping or breakage;
dock editor/history text AA remains the tell.

Exact mean, all 48 frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`
vs the `c7ba18e` CI snaps, `xtask compare` \u03948
whole-frame 1280x820, per-frame 2dp, means from
those: **18-surface mean 95.8154%** (95.82,
**4.1846 behind**), up from 95.5827 at `f5a3303` on
the same refs; **per-image mean 95.3421%** (95.34,
4.6579 behind), up from 95.0867. Exact vs 49fe014 =
latest koko main at write time.

Per-surface (light/dark, mean): composer
97.45/97.31 (97.38), sidebar 97.44/97.32 (97.38),
tasks 96.96/96.83 (96.90), settings-accounts
96.76/96.71 (96.74), schedules 96.74/96.51 (96.63),
settings-agents 96.69/96.38 (96.54), onboarding
96.63/96.33 (96.48), machines 96.42/96.31 (96.37),
requests 95.76/95.67 (95.72), palette 95.77/95.46
(95.62), settings-appearance 95.56/95.42 (95.49),
picker 95.41/95.25 (95.33), settings-general
95.20/95.05 (95.13), transcript 95.17/94.99 (95.08),
projects 94.83/94.67 (94.75), find 94.77/94.58
(94.68), terminal 94.68/94.48 (94.58), dock 93.92
(7 tabs: files 94.91/94.70, notes 94.71/94.46,
previews 94.28/94.06, pulls 94.03/93.83, changes
93.98/93.67, history 93.55/93.28, editor
92.86/92.59 worst tab; editor-dark worst frame).

Windows zips refreshed from the `c7ba18e`
`koko-windows` artifact of CI 51461594559 (the
measured build itself, linux + windows green),
verified byte-identical to the artifact download,
single-entry, `unzip -t` clean both:
`~/workspace/koko-rune-windows-single.zip`
53,654,138 B sha256
`9cecf9bd821a4a7ce9dcc81e84c135a2e24873615d2d90f6d87c6bb3357a2227`
(exactly `koko-rune.exe`, 135,976,448 B);
`~/workspace/koko-rune-windows-installer.zip`
58,354,887 B sha256
`425871e749f75e89c46599b8b51975393415ae2b8784cb3d5f3441e7e375f484`
(exactly `koko-rune-setup.exe`, 58,889,751 B).
Bundled kokod 49fe014, own KokoRune data/port/token.
These supersede the round-9 `64764b7` zips and the
interim on-disk build. Unsigned, SmartScreen may
warn; Grope device test still zero \u2014 not
release-ready.

Owed, in order: (1) re-chase pin if koko main moves
past 49fe014 (refs + bundled kokod + harness bump);
(2) parity worst-first dock editor/history, terminal,
find, projects, transcript; (3) zip refresh from
later main once its windows job is green; (4) device
test, signing.

---

# Report: koko-rune `f5a3303` vs v1 refs `49fe014` (0.4.3) — round 9

Round-9 pin+deliver lane, 2026-12-24. Pin chase past
49fe014: koko main via `git ls-remote` and the GitHub
API is still exactly
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3) —
not past it — so no refs/kokod bump owed or made;
refs, bundled kokod pin and harness stay at 49fe014,
which remains latest koko main at write time.

Measured build: merged main `f5a3303` (round-8
structural + sweep8 + usage-dialogs/terminal-VT
merges). CI 51452024429: linux completed success
(22:21:04–22:23:30Z), snaps artifact (69 PNGs)
copied to `parity/*.png` (56 tracked files changed);
windows job still in progress at write time (started
22:21:00Z, prior windows jobs ~65 min) — windows-green
for `f5a3303` itself is NOT yet verified.
Eye-checked sidebar-selected light, picker-open
light, dock-editor dark: v1-like, no clipping or
breakage; dock editor/history text AA remains the
tell.

Exact mean, all 48 frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`
vs the `f5a3303` snaps, `xtask compare` Δ8
whole-frame 1280x820, per-frame 2dp, means from
those: **18-surface mean 95.5827%** (95.58,
**4.4173 behind**), up from 95.3900 at `64764b7` on
the same refs; **per-image mean 95.0867%** (95.09,
4.9133 behind), up from 94.8815. Exact vs 49fe014 =
latest koko main at write time.

Per-surface (light/dark, mean): composer
97.21/97.05 (97.13), sidebar 97.17/97.04 (97.11),
tasks 96.96/96.83 (96.90), settings-accounts
96.76/96.71 (96.74), schedules 96.74/96.51 (96.63),
onboarding 96.63/96.33 (96.48), machines
96.42/96.31 (96.37), settings-agents 95.75/95.46
(95.61), settings-appearance 95.55/95.41 (95.48),
requests 95.49/95.39 (95.44), palette 95.36/95.05
(95.21), settings-general 95.20/95.05 (95.13),
picker 95.17/94.99 (95.08), transcript 94.87/94.66
(94.77), find 94.47/94.26 (94.37), projects
94.36/94.14 (94.25), terminal 94.35/94.13 (94.24),
dock 93.60 (7 tabs: files 94.62/94.40, previews
93.95/93.72, notes 94.42/94.16, pulls 93.75/93.52,
changes 93.59/93.26, history 93.26/92.90, editor
92.57/92.26 worst tab; editor-dark worst frame).

Windows zips refreshed from the latest windows-green
ancestor of main, `64764b7` (CI 51443452796 completed
success, linux + windows green, windows
21:34:43–22:39:48Z), verified byte-identical to the
artifact download, single-entry, `unzip -t` clean
both: `~/workspace/koko-rune-windows-single.zip`
53,500,318 B sha256
`e1e1e92f5fef1fbff0becc8945bf687d5d33c042aa62988b620f0b489af0149a`
(exactly `koko-rune.exe`, 135,451,648 B);
`~/workspace/koko-rune-windows-installer.zip`
58,277,924 B sha256
`b98b6212218c76e5ba642f38f401ea206c835a790bd188ad00bd3e50b44169a5`
(exactly `koko-rune-setup.exe`, 58,812,593 B).
Bundled kokod 49fe014, own KokoRune data/port/token.
These supersede the on-disk `d5fcd64` build (identified
by hash match against its artifact) and the round-8
`8c217f0` zips; they are NOT the `f5a3303` build.
Unsigned, SmartScreen may warn; Grope device test
still zero — not release-ready.

Owed, in order: (1) confirm windows green for
`f5a3303` (CI 51452024429), download `koko-windows`,
replace both zips, verify single-entry/`unzip -t`,
record size/sha256 here + handoff; (2) re-chase pin
if koko main moves past 49fe014; (3) parity
worst-first dock editor/history, terminal, projects,
find, transcript; (4) device test, signing.

---

# Report: koko-rune `64764b7` vs v1 refs `49fe014` (0.4.3) — round 8

Round-8 pin+deliver lane, 2026-12-24. Pin chase:
koko main via `git ls-remote` is still exactly
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3) —
not past it — so no refs/kokod bump owed or made;
refs, bundled kokod pin and harness stay at 49fe014,
which remains latest koko main.

Windows CI confirmed (API back, no rate limit hit):
CI 51430795266 at `8c217f0` completed success,
linux + windows both green (windows
20:27:58–21:33:28Z). Current main `64764b7` CI
51443452796: linux success, windows still
in_progress at write time (started 21:34:43Z;
previous windows job took ~65 min) — windows-green
for `64764b7` itself is NOT yet verified, and the
zips below are the `8c217f0` build, not `64764b7`.

Zips refreshed from the `8c217f0` `koko-windows`
artifact and verified byte-identical to the artifact
download, single-entry, `unzip -t` clean both:
`~/workspace/koko-rune-windows-single.zip`
53,442,969 B sha256
`60baa5c7d6b4c61f7e873dca0f29cb5b5b4900dd92425720676728f2d9ae3979`
(exactly `koko-rune.exe`, 135,306,752 B);
`~/workspace/koko-rune-windows-installer.zip`
58,228,489 B sha256
`c715f2bae6c9942c870db6e0fb654ac2d0b9c6ee2570d9c0a16c10759701290e`
(exactly `koko-rune-setup.exe`, 58,763,159 B).
Bundled kokod 49fe014, own KokoRune data/port/token.
Unsigned, SmartScreen may warn; Grope device test
still zero — not release-ready. The round-6/7 owed
zip refresh is closed for `8c217f0`; refresh again
from `64764b7` (or later main) once its windows job
is green.

Screenshots refreshed: snaps artifact (69 PNGs) from
CI 51443452796 linux at `64764b7` copied to
`parity/*.png` (54 tracked files changed).
Eye-checked sidebar light, picker light,
dock-editor dark: v1-like, no clipping/breakage;
dock editor/history text AA remains the tell.

Exact mean, all 48 frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`
vs the `64764b7` snaps, `xtask compare` Δ8
whole-frame 1280x820, per-frame 2dp, means from
those: **18-surface mean 95.3900%** (95.39,
**4.6100 behind**), up from 95.1131 at `8c217f0` on
the same refs; **per-image mean 94.8815%** (94.88,
5.1185 behind), up from 94.6035. Exact vs 49fe014 =
latest koko main at write time.

Per-surface (light/dark, mean): composer
97.21/97.05 (97.13), sidebar 97.17/97.04 (97.11),
onboarding 96.63/96.33 (96.48), settings-accounts
96.45/96.38 (96.42), tasks 96.46/96.32 (96.39),
schedules 96.46/96.29 (96.38), machines
96.02/95.88 (95.95), settings-agents 95.67/95.36
(95.52), settings-appearance 95.41/95.25 (95.33),
requests 95.30/95.32 (95.31), palette 95.36/95.05
(95.21), picker 95.14/94.96 (95.05), transcript
94.87/94.67 (94.77), find 94.48/94.27 (94.38),
projects 94.24/93.99 (94.12), terminal 94.21/93.98
(94.10), settings-general 94.14/93.97 (94.06),
dock 93.36 (7 tabs: files 94.48/94.26, previews
93.82/93.58, notes 93.68/93.25, pulls 93.57/93.36,
changes 93.45/93.12, history 93.12/92.76, editor
92.42/92.11 worst tab; editor-dark worst frame).

Owed, in order: (1) confirm windows green for
`64764b7`/later main, download `koko-windows`,
replace both zips, verify single-entry/`unzip -t`,
record size/sha256 here + handoff; (2) re-chase pin
if koko main moves past 49fe014; (3) parity
worst-first dock editor/history, settings-general,
terminal/projects; (4) device test, signing.

---

# Report: koko-rune `8c217f0` vs v1 refs `49fe014` (0.4.3) — round 7 check

Round-7 pin+deliver lane, 2026-12-24. Pin chase:
koko main checked once at lane start and was still
exactly `49fe014` (0.4.3, merge PR #1673) — not past
it — so no refs/kokod bump owed or made. The next
GitHub API call (CI run list for koko-rune) returned
403 API rate limit exceeded; per hard-stop rule no
further GitHub API calls were made in this lane.
Therefore windows-green for CI 51430795266 (and any
run for docs head `0f2e72f`) and the `koko-windows`
artifact download / zip refresh remain UNVERIFIED
and owed after the rate-limit reset — same owed
item as round 6, not closed here.

Exact mean re-verified locally from the committed
snaps (no new screenshots: code head unchanged at
`8c217f0`, docs head `0f2e72f`): all 48 frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`
re-compared with `xtask compare` Δ8 whole-frame
1280x820. Result identical to round 6:
**18-surface mean 95.1131%** (95.11, **4.8869 behind**),
**per-image mean 94.6035%** (94.60, 5.3965 behind).
Worst: dock 93.0750 (editor-dark 91.91 worst frame),
projects 93.80, terminal 93.9150. Eye check:
dock-editor-dark v1-like, no clipping/breakage;
text-density AA remains the tell.

Zips on disk re-verified but still stale round-5
`bb9b596` (CI 51413059557), NOT `8c217f0`:
single 53,310,150 B sha256
`666de55333285e7abbe3d8463559bf036c9e3c82315ac0ee6b94f3b49f121adc`
(exactly `koko-rune.exe`), installer 58,136,877 B
sha256
`b647f09ea7c09402a68a523c99b225d70d3612f227468c5f2614fbbf029cceb3`
(exactly `koko-rune-setup.exe`); `unzip -t` clean
both. Unsigned, SmartScreen may warn; Grope device
test still zero — not release-ready.

Owed, in order: (1) after API reset, confirm
windows CI green for current main, download
`koko-windows`, replace both zips, verify
single-entry/`unzip -t`, record size/sha256 here +
handoff; (2) re-chase pin if koko main moves past
49fe014; (3) parity worst-first dock/projects/
terminal; (4) device test, signing.

---

# Report: koko-rune `8c217f0` vs v1 refs `49fe014` (0.4.3)

Round-6 pin+deliver lane, 2026-12-24. Pin chase: koko
main re-checked repeatedly during the lane and at
write time is still exactly
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (0.4.3) —
not past it. So no refs/kokod bump was owed or made:
`reference-49fe014/` refs, bundled kokod pin
(`src/bundle.rs`, CI checkout) and harness branches
stay at 49fe014, which remains latest koko main.

Measured build: koko-rune main `8c217f0` (round-6
merges incl. parity-sweep6, dock-hist-editor-r6,
owed-spaces-filter, schedules-editor, find-in-diff,
terminal-vt-marks, dock-history-parity). CI run
51430795266: linux success (snaps artifact, 69 PNGs,
copied to `parity/*.png`, 62 tracked files changed);
windows job was still in progress when the GitHub API
rate limit (403) stopped further API polling in this
lane, so windows-green and the refreshed zips from
this run are NOT yet verified here — see Deliverables.

Δ8 = % pixels within 8/255 per RGB channel, whole
frame 1280x820, all 48 reference frames under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`;
dock's 7 tabs count as one surface, so 18 surfaces.
Per-frame values at 2dp; means computed from those.

## Headline (round 6, `8c217f0`)

- **18-surface mean 95.11%** (95.1131 from 2dp
  frames) — **4.89%** behind. Exact vs 49fe014 =
  latest koko main at write time. Up from 94.93
  (94.9301) at `bb9b596` on the same refs
  (round-5 section below).
- **Per-image mean 94.60%** (94.6035, 48 frames) —
  5.40% behind.
- Not release-ready: Grope's Windows device test is
  still zero, build unsigned (SmartScreen may warn).
  Seeded-scene parity only; interaction-only items
  paint nothing in seeded frames, unmeasured by Δ8.

## Per-surface Δ8 (light / dark, surface mean, behind)

| surface | light | dark | mean | behind |
| --- | ---: | ---: | ---: | ---: |
| composer | 97.07 | 96.92 | 97.00 | 3.01 |
| sidebar | 97.06 | 96.91 | 96.99 | 3.02 |
| onboarding | 96.63 | 96.33 | 96.48 | 3.52 |
| tasks | 96.46 | 96.32 | 96.39 | 3.61 |
| schedules | 96.30 | 96.09 | 96.20 | 3.81 |
| machines | 95.88 | 95.62 | 95.75 | 4.25 |
| settings-agents | 95.67 | 95.36 | 95.52 | 4.49 |
| settings-accounts | 95.29 | 95.18 | 95.24 | 4.77 |
| palette | 95.12 | 94.88 | 95.00 | 5.00 |
| settings-appearance | 95.03 | 94.86 | 94.95 | 5.06 |
| picker | 94.69 | 94.52 | 94.61 | 5.40 |
| requests | 94.70 | 94.37 | 94.54 | 5.47 |
| transcript | 94.55 | 94.41 | 94.48 | 5.52 |
| find | 94.16 | 94.00 | 94.08 | 5.92 |
| settings-general | 94.14 | 93.97 | 94.06 | 5.95 |
| terminal | 94.03 | 93.80 | 93.92 | 6.09 |
| projects | 93.91 | 93.69 | 93.80 | 6.20 |
| dock (7 tabs) | — | — | 93.08 | 6.93 |

Dock tabs (light / dark, tab mean): files
94.30/94.08 (94.19), previews 93.63/93.40 (93.52),
notes 93.50/93.07 (93.29), changes 93.30/92.87
(93.09), pulls 92.84/92.60 (92.72), history
92.84/92.50 (92.67), editor 92.21/91.91 (92.06,
worst tab; editor-dark worst frame).

Eye check (sidebar-selected light, dock-editor dark,
picker light, dock-history dark): v1-like geometry,
no clipping/breakage; remaining tells are text
density / LCD-fringe AA ceiling (`docs/text-aa.md`),
worst in dock editor/history code/commit text.

## Deliverables

- Screenshots refreshed: `parity/*.png` from CI
  51430795266 snaps (69 PNGs, 62 tracked changed).
- Windows zips: NOT refreshed in this lane. On disk
  `~/workspace/koko-rune-windows-single.zip` /
  `-installer.zip` are still the round-5 `bb9b596`
  build (CI 51413059557, hashes in the round-5
  section below) — do not present them as `8c217f0`.
  Owed once the GitHub API rate limit resets:
  confirm CI 51430795266 windows green, download its
  `koko-windows` artifact, replace both zips, verify
  single-entry + `unzip -t`, record size/sha256 here
  and in `docs/handoff-draft.md`.
- Unsigned; double-click single exe, own
  data/port/token, bundled kokod 49fe014, v1
  untouched (once refreshed).

## Owed list

Parity, worst first: dock (93.08; editor 92.06,
history 92.67), projects (93.80), terminal (93.92),
settings-general (94.06), find (94.08). Carried owed
items: `docs/v1-49fe014-delta.md`, delta-141
residuals, report-62b5248 owed list where not closed.
Release owed: zip refresh above, Grope's Windows
device test, signing (his cert decision), signed
APK/mobile later. Re-chase the pin the moment koko
main moves past 49fe014 with code.

---

# Report: koko-rune `bb9b596` vs v1 refs `49fe014` (0.4.3)

Round-5 pin+deliver lane, 2026-12-24. Pin chase first:
koko main moved past `dfd123f` with code — through
`62b5248` (0.4.2) and `141fec4` to
`49fe0143281d34c0b9e910aac54c499b6442cd5e`
(2026-12-23T17:09:43Z, merge PR #1673, release 0.4.3),
verified still koko main at report time. So the pin was
bumped, not held: refs re-captured at 49fe014
(`docs/refs-49fe014.md`, delta audit
`docs/v1-49fe014-delta.md`: 21 commits past 141fec4,
wire additive only), bundled kokod pin moved with it
(`src/bundle.rs`, CI checkout, `docs/bundled-kokod.md`),
and the desktop delta ported by the sibling lanes
(changes multi-select, result-unknown rows, terminal
exit marks, schedules hidden-runs note, find
visible-count) and merged. `reference-141fec4/` dirs
dropped at `bb9b596` once the new gate was accepted.

Measured: merged koko-rune main `bb9b596` (pin +
delta-49f + worst5 + owed-md-outline lanes), CI run
51413059557 green linux+windows (fmt/clippy/test,
headless snaps, bundled kokod at 49fe014, exe+installer,
bundled-daemon smoke, upgrade path, silent
install/uninstall), unsigned. Snaps from that run's
`snaps` artifact (69 PNGs) copied to `parity/*.png`
(62 tracked files changed; the rest gitignored, on
disk only, as before).

Δ8 = % pixels within 8/255 per RGB channel, whole frame
1280×820, `xtask compare`, all 48 reference frames
under `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`;
dock's 7 tabs count as one surface, so 18 surfaces.
Per-frame values are xtask's 2dp output; means are
computed from those.

## Headline

- **18-surface mean 94.93%** (94.9301 from 2dp frames)
  — **5.07%** behind (100 − mean). Exact vs 49fe014,
  which is latest koko main at report time; if main
  moves, this stops being vs latest and the next chase
  is owed. Up from 94.66 on these refs at `1a74ba0`
  (pin bump, before worst5/delta merges,
  `docs/refs-49fe014.md`) and 94.61 vs 62b5248 refs at
  `b3d40c1` (`docs/report-62b5248.md`) — different refs,
  so the honest same-refs gain is 94.66 → 94.93.
- **Per-image mean 94.30%** (94.2979, 48 frames) —
  5.70% behind. Lower than the surface mean because
  dock (14 frames, worst surface) weights fully here.
- Not release-ready: Grope's Windows device test is
  still zero, build unsigned (SmartScreen may warn).
  The number is seeded-scene parity, not "0.4.3 fully
  ported"; interaction-only delta items (multi-select
  gestures, result-unknown rows) paint nothing in the
  seeded frames and are unmeasured by Δ8.

## Per-surface Δ8 (light / dark, surface mean, behind)

| surface | light | dark | mean | behind |
| --- | ---: | ---: | ---: | ---: |
| composer | 97.01 | 96.86 | 96.94 | 3.06 |
| sidebar | 96.99 | 96.84 | 96.91 | 3.09 |
| onboarding | 96.60 | 96.30 | 96.45 | 3.55 |
| tasks | 96.28 | 96.14 | 96.21 | 3.79 |
| schedules | 96.30 | 95.91 | 96.10 | 3.90 |
| settings-agents | 95.64 | 95.34 | 95.49 | 4.51 |
| settings-accounts | 95.10 | 94.99 | 95.04 | 4.96 |
| palette | 95.05 | 94.69 | 94.87 | 5.13 |
| settings-appearance | 94.85 | 94.66 | 94.75 | 5.25 |
| picker | 94.67 | 94.45 | 94.56 | 5.44 |
| machines | 94.93 | 94.17 | 94.55 | 5.45 |
| requests | 94.64 | 94.30 | 94.47 | 5.53 |
| transcript | 94.49 | 94.34 | 94.41 | 5.59 |
| find | 94.10 | 93.94 | 94.02 | 5.98 |
| settings-general | 94.03 | 93.81 | 93.92 | 6.08 |
| terminal | 94.00 | 93.78 | 93.89 | 6.11 |
| projects | 93.85 | 93.63 | 93.74 | 6.26 |
| dock (7 tabs) | — | — | 92.40 | 7.60 |

Dock tabs (light / dark, tab mean): files 94.27/94.05
(94.16), previews 93.60/93.37 (93.48), notes
93.47/93.04 (93.25), changes 93.04/92.53 (92.78),
pulls 92.81/92.57 (92.69), editor 91.29/91.00
(91.15), history 89.80/88.78 (89.29, worst tab;
history-dark is the worst frame in the set).

Eye check (picker light, dock-history dark, plus the
49fe014 refs sidebar/changes/terminal light): picker
panel at v1 geometry, all agent/model rows visible, no
clipping; dock history list with filter row and commit
graph reads v1-like; no layout breakage, no
WhatsNew/error dialog in refs. Remaining tells are the
known ones: dock history/editor text density
(LCD-fringe AA ceiling, `docs/text-aa.md`).

## Deliverables (from CI 51413059557 `koko-windows`)

- `~/workspace/koko-rune-windows-single.zip` —
  53,310,150 bytes, sha256
  `666de55333285e7abbe3d8463559bf036c9e3c82315ac0ee6b94f3b49f121adc`,
  contains exactly `koko-rune.exe` (134,839,808 bytes,
  kokod 49fe014 embedded). Double-click, own
  data/port/token, v1 untouched.
- `~/workspace/koko-rune-windows-installer.zip` —
  58,136,877 bytes, sha256
  `b647f09ea7c09402a68a523c99b225d70d3612f227468c5f2614fbbf029cceb3`,
  contains exactly `koko-rune-setup.exe` (58,671,998
  bytes, per-user Inno, no admin, silent
  install/uninstall CI-tested).
- Both zips verified locally: single entry each,
  `unzip -t` clean, no JS/TS/Python (also CI-gated).
  Unsigned.

## Owed list

Parity iteration, worst first: dock history/editor
tabs and the dock set generally (92.40), projects
(93.74), terminal (93.89), settings-general (93.92),
find (94.02).

Carried owed items and named gaps live in
`docs/v1-49fe014-delta.md` (mobile PR-card long-press
not ported, desktop-first), `docs/delta-141a.md` /
`docs/delta-141-b.md` residuals, and the owed list in
`docs/report-62b5248.md` where not closed since.
Release owed: Grope's Windows device test, code
signing (his cert decision), signed APK/mobile later.
Re-chase the pin the moment koko main moves past
49fe014 with code.
