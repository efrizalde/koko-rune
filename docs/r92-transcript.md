# r92 transcript — fence rules

Gap vs koko v1 pin `4dcaca7` (v0.5.8): `parse_blocks`
knew only a naive ` ``` ` fence — any line starting
with three backticks opened, any line starting with
three backticks closed. So a `~~~` tilde fence painted
as joined prose, a ` ```` ` fence showing a markdown
example closed at the inner ` ``` ` (lang read as
`` `md ``), a ` ```rust ` line inside a body closed
the block early, and ` ```code``` inline ` swallowed
the rest of the message as code.

v1 evidence: the fence rules already recorded in-repo
from v1 — `FENCE_RE` behind `fence_marker`
(`src/transcript.rs`, r71 details close) and
`FENCE_LINE` (docs/composer-r69.md): up to 3 leading
spaces, a run of 3+ backticks or tildes, a closing
fence carries no info string and is at least as long
as its opener, a backtick fence's info string cannot
contain a backtick, tilde info may, an unclosed fence
runs to the end. v1's native GFM renderer paints the
same blocks in the transcript.

Port (`src/transcript.rs` only): `parse_blocks` opens
via new `fence_open` (`fence_marker` + the
backtick-in-info rule) and closes only on the same
marker, at least as long, alone on its line. Body
lines shed up to the opener's indent, as the native
renderer does. Lang stays the trimmed info string, so
`suggestion:3-5` and diff fences are untouched.
Preview surfaces share `parse_blocks`, so they lift
the same fences.

Test: `fences_lift_like_v1` covers tilde lift,
longer-opener holding inner fences, backtick-in-info
staying prose, tilde info with backticks + indent
shed + unclosed-to-end, and 4-space indent staying
prose.

Residual transcript gaps: fences inside quote/list
prefixes (v1 `FENCE_LINE` admits `> `/`- ` prefixes;
the port's quote/list arms still join those lines as
text), `+ ` bullets, nested lists, indented code
blocks, link reference definitions painting as prose.
