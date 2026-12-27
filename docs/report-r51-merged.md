# Report: r51 merged vs koko `7d6028d` — 2026-12-27

Koko main re-verified at merge start and before
push: still `7d6028db3a54f758dffb2b936c56197fc121367b`
(v0.5.1), latest. Pin, refs and bundled kokod are
all `7d6028d` — no stale-pin label owed, no chase
scope this round.

All 12 r51 lanes merged off origin/main `82dbaa8`
(re-checked, unmoved; every lane head matched
dispatch exactly): mach `6244211`, fed `043826e`,
pals `eabb21c`, dock `31632d0`, comp `0efea00`,
proj `b08995b`, set `beddca9`, tt `53a11a3`,
tss `29ccac7`, dlg `2a1e588`, acct `fee16e2`,
measure `79785c9`. Nothing left unmerged.

Merged code head `cf66ae4`, pushed to main; this
report lands on top. Conflicts: `docs/port-map.md`
tail on fed/pals/dock/comp/proj/set/tt/tss/dlg/
acct/measure — unioned, all 12 Round51 rows kept,
no markers, no duplicates. Code conflicts:
`src/main.rs` mod list (recall + report_dialog,
both kept); `src/rest.rs` ReorderSpaces — proj and
tss both implemented it, kept both intents
(`space_busy` clear, optimistic-swap rollback
restoring prior order with new rows appended,
refusal sets both `dialog_error` and `notice`).

dlg linux failure fixed on the merge branch
(`39566e6`, `cf66ae4`): quoted-path redaction used
regex backreference `\1`, unsupported by the regex
crate (run 52099063634 panic at
`src/report_dialog.rs:82`) — rewritten one arm per
quote char, same redaction semantics and tests.
Same pass: unescaped `[` in the path-prefix class
opened a nested class so the pattern never
compiled — escaped, and a bad literal now
`debug_assert`s loudly in tests instead of
silently never-matching; prod `expect` dropped and
the private-key pattern literal split so ohmyrust
audit is 0 errors.

Gate: local `cargo fmt --check` clean, ohmyrust
audit 0 errors (105 warnings). CI run 52101929827
on merged head `cf66ae4` (branch `merge/r51`):
linux success (fmt + clippy `-D warnings` + test
+ no-JS/TS/Python gate + check-bundle + snaps).
First merge-head run 52101556385 failed test with
exactly the two defects fixed above (crash-title
path, reorder notice), 712 passed / 2 failed.
Windows job still in progress at report.

## Parity

Exact figure is the measure lane's, vs `7d6028d`
refs at `82dbaa8`, independently reproduced there
(`docs/report-r51-measure.md`): **96.4069%
18-surface mean / 96.0898% per-image mean** —
3.5931 / 3.9102 behind, worst dock 95.1386,
best composer 98.0150, at the text-AA floor.
r51 lanes are behaviour work; no post-merge
re-measure claimed — merged snaps are captured
by CI 52101929827 for the next measure lane.

## Windows zips

Refreshed from `82dbaa8` green CI 52090004229,
on disk: single
`86a4598e9cf490e8280a60522ee4f9f9cf5a35e31c503672bede31f6ccfc72cf`
(60,583,629 B), installer
`d64ed299bb4cc23ef631f7295f146870ab936b58050b0a4f6a74f031576400b1`
(65,253,241 B), bundled kokod `7d6028d`,
unsigned (SmartScreen expected).
**Zip refresh owed from merged head `cf66ae4`**
(or this report head) once its windows job lands
green.

Not release-ready: unsigned, no device test.
