# Pulls r67: published reports, guided review, Actions/Issues delta

v1 delta `44e1640` (v0.5.7) .. `4dcaca7` (v0.5.8), pulls surface.
Recorded from v1 source at `4dcaca7` (`apps/gpuix/src/pulls/`,
`crates/koko-protocol/src/methods.rs`, `packages/koko-client/src/types.ts`,
`crates/koko-daemon/src/review_guide.rs`).

## Ported: Reports beside the description (#1070)

v1 `pulls/detail/Reports.tsx` + `reportsModel.ts`, mounted by
`Summary.tsx` under the description at reading width. Rune's PR
surface is the dock PRs & issues detail pane, so the section lands
there, under the description body, live only (seeded scenes never
fetch, parity snaps unchanged).

- `github.actions.artifacts {project_id, repo?, head_sha}` lists the
  head commit's report artifacts once per head (triggered when the
  `github.pr.detail` read lands a `head_sha`; a moved head resets and
  re-lists, the same head never re-reads). Nothing polls.
- No reports, no section — including a failed list (v1: optional
  beside the checks, not an error card) and while the list is in
  flight.
- Artifact rows: chevron, truncated name, size (`812 B` / `46 KB` /
  `1.3 MB`, v1 `reportSize` exact), `Expired` rows dimmed, padded to
  the shared left edge, never openable. Screen-reader labels are v1's
  `reportArtifactLabel` / `reportFileLabel` words.
- Opening an artifact reads its files
  (`artifact_id` added); one read at a time — the busy row carries a
  spinner, other rows paint at 0.55 opacity and take no press.
  Held files never re-read. A read failure paints the daemon's words
  in red with a ghost Retry (v1 `load` clears the error first).
- Empty artifact: "No Markdown or HTML reports in this artifact."
- File rows: path truncated, `Markdown` / `HTML source` / `Too large`
  at the right, one file open at a time. Too large: "This report is
  {size}, too large to open here." HTML opens as source text only in
  a mono well, never rendered. Markdown renders in place with
  headings capped under the 14px Reports heading (v1 heading sizes
  14/13.5/13 semibold; Rune's Markdown painter has one heading size,
  so ATX/setext headings outside fenced code demote to bold body
  lines — `cap_report_headings`, tested).

Deviations, named: the dock detail is narrower than v1's Summary
column, so v1's 28/22 section spacing and −6 row bleed become
18/16 with a divider rule and no bleed; the busy spinner is the
static glyph (the rotating spinner needs frame state the pane does
not carry); report Markdown links follow Rune's existing PR-body
Markdown painter rather than v1's https-only `openUrl` guard.

## Guided review (#426): daemon-only in v1, client recognition ported

`github.pr.guide.get` / `github.pr.guide.set` and the
`PrGuideStep` / `PrReviewGuide` / `PrGuideResult` shapes landed in
the protocol, and the daemon stores one reading order per PR
(mechanical steps stored last, `stale` when the asked-about head
moved). v1's own daemon note is explicit: "This is the storage and
contract slice. The Guide tab, the agent run that writes a guide
from a read-only checkout, and the agent tools that call these
methods land on top of it." No desktop surface reads the guide at
`4dcaca7` (verified: no `guide.get` consumer outside protocol,
client types, and the daemon), so there is no desktop-visible
behavior to port 1:1 and inventing a Guide tab would break parity.
`src/protocol.rs` carries the client recognition ahead of that
surface (params builder omitting absent repo/head, parser, stale
never painting without a guide), following the r54 protocol-delta
precedent. `guide.set` is an agent/operate write; no client write
is wired.

## Actions/Issues delta (#479): blocked on surfaces Rune does not have

The whole `ActionsPage.tsx` (+40/−7) and `IssuesPage.tsx` (+34/−4)
delta is negative-cache wiring: a deleted/denied repository's
permanent miss (`not_found` / `permission`, never a
`gh_rate_limit` permission problem) is remembered for the shared
60s window (`sharedNegativeCache`), explicit refresh / filter
change bypasses, timer/remount/reconnect do not, and the remembered
miss replays as "Permission denied" / "No such repository".

Rune has no Actions page at all, and its issues surface is the dock
list subset, not v1's `IssuesPage`. The shared negative cache also
does not exist client-wide in Rune yet (v1 consumers span composer
branch notice, dock PDF preview, mobile, … — other lanes), and dock
fetch errors arrive as plain strings with the daemon problem kind
already dropped (`call_rpc` maps to `error.message`), so a
permanent miss cannot be told from a transient one without
plumbing problem kinds through every dock settle arm. Porting the
wiring honestly needs that shared cache + kind plumbing first;
faking it from message text would misremember transient failures.
Left for the lane that lands the negative cache; the exact v1
semantics above are the spec to wire into Actions/Issues then.
