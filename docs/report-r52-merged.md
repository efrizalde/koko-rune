# Report: r52 merged vs koko `7d6028d` — 2026-12-27

Koko main re-verified at merge start and before
push: still `7d6028db3a54f758dffb2b936c56197fc121367b`
(v0.5.1), latest. Pin, refs and bundled kokod are
all `7d6028d` — no stale-pin label owed, no chase
scope this round.

All 12 r52 lanes merged off origin/main `30853b7`
(re-checked, unmoved; every lane head matched its
origin branch and dispatch exactly): measure
`cafa520`, pals `a8ff878`, dock `5846bd9`, comp
`3637922`, set `51c2e49`, mach `40020ce`, acct
`fd5ea9a`, tss `5199c84`, tt `60d8c78`, dlg
`372220e`, proj `db60356`, usage `0684557`.
Nothing left unmerged.

Merged code head `30fb2c9`, pushed to main; this
report lands on top. Conflicts: `docs/port-map.md`
tail on pals/dock/comp/set/mach/acct/tss/tt/dlg/
proj/usage — unioned, all 12 Round52 rows kept,
no markers. Code conflicts, both intents kept:

- `src/rest.rs` snooze dialog (dlg × proj): proj's
  custom-time field, error line, Wake-now footer
  and Change-snooze title/desc inside dlg's
  `dialog_shell_nav`, so outside-press still closes
  it as a nav dialog.
- `src/rest.rs` snooze clock (proj × usage):
  usage's local wall-clock wins over proj's UTC —
  preset label, wake label and a bare custom
  `YYYY-MM-DD HH:MM` instant all read the reader's
  clock, each with a pinned-offset core so tests
  pin a zone; proj's custom parser, dialog target
  and wake wording kept whole.

Lane CI confirmed: mach `52106215049` and comp
`52105420036` linux success; dock `52105694938`
and proj `52105336503` linux failure, fixed on
the merge branch in `30fb2c9`, not dropped:

- dock: the cast `expect` sat on the `stepped` let
  while the cast was the next line (4 clippy
  errors); one let now carries value and cast.
- proj: dead `apply_snooze` deleted (its test
  drives `snooze_preset_at` on the selected row);
  `wake_label`'s bool param is now a `WakeUntil`
  enum (`fn_params_excessive_bools`).
- Merge-only test breaks neither lane saw alone:
  mach's `ThreadRow` init gains proj's
  `snoozed_until`/`snoozed_indefinitely`/`cwd`/
  `model` fields; dlg's outside-press test
  constructs `Dialog::Snooze { idx, id }`.

Gate: local `cargo fmt --check` clean, clippy
`--all-targets -D warnings` clean, ohmyrust audit
0 errors (105 warnings). CI run `52111425417` on
merged head `30fb2c9` (branch `merge/r52`): linux
success (fmt + clippy `-D warnings` + test +
no-JS/TS/Python gate + check-bundle + snaps).
First merge-head run `52110386017` at `a01926f`
failed linux on exactly the dock/proj defects
fixed above. Windows job still in progress at report
(comp lane windows green, run `52105420036`;
dock/mach/proj windows also still in progress).

## Parity

Exact figure is the measure lane's, vs `7d6028d`
refs at `30853b7` (`docs/report-r52-measure.md`):
**96.4069% 18-surface mean / 96.0898% per-image
mean** — 3.5931 / 3.9102 behind, worst dock
95.1386, best composer 98.0150, at the text-AA
floor. r52 lanes are behaviour work; no
post-merge re-measure claimed — merged snaps are
captured by CI `52111425417` for the next measure
lane.

## Windows zips

On disk, refreshed by the measure lane from
`cf66ae4` (r51 merged code; `30853b7` docs-only on
top): single
`79971e7840d97a1c0a2f0eef8dac1c0eff4352acf4e9871bcb0b5e507a73350c`
(60,794,820 B, one entry `koko-rune.exe`),
installer
`6dcfd6d43a1dd12004b6f19958cf05748d23c7677af9c2cc09cc82a62f6630be`
(65,372,357 B, one entry `koko-rune-setup.exe`),
bundled kokod `7d6028d`, unsigned (SmartScreen
expected). **Zip refresh owed from merged head
`30fb2c9`** (or this report head) once its windows
job lands green — it had not within this lane's
bound.

Not release-ready: unsigned, no device test.
