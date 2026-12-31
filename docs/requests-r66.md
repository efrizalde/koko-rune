# r66 requests: connector / notes-tasks / plan cards + answer floor

Audit (2026-12-31, off origin/main d537b01; pin koko
44e1640 v0.5.7; requests 86.18 vs reference-fa16153 is
the seeded frame — composer single-row delta + stack
geometry, other lanes — not card code, per
docs/requests-r64.md): r64 owed exactly these, all
still generic on main. v1 judge read as text at
44e1640: `requests/model.ts` + `koko-client`
`userInput.ts` (`connectorApproval`,
`notesTasksConsent`, `planReadOnce`, `answerFloorMs`).

Ported 1:1 (`request_from_approval`, copy exact):

- Connector (Codex per-app Computer Use elicitation,
  `mcp_elicitation` + `codex_approval_kind`): "Allow
  {connector} to use {app}?" (message fallback, then
  "Allow {connector}?"), subtitle or the window/click/
  type warning, chip = serverName, plug glyph. Rows:
  Allow once (`submit {action:"accept",content:{}}`),
  Allow `{connector}` for this session only when
  `persist` includes "session"
  (`_meta:{persist:"session"}`), Decline.
- Notes/tasks (`koko_notes_tasks`, six actions):
  "{summary}?" title (task/note fallback), notesMeta
  exact (Lands in Inbox / priority / criteria plural,
  New title “…” / Replaces the text, claim Running),
  preview paints in the well under the meta, rows
  Allow once / Allow for this thread / Decline.
- ExitPlanMode: "Start implementing this plan?", Plan
  mode chip, plan text in the well (no plan = "Review
  the plan above before continuing." meta), rows Start
  implementing / Keep planning and tell Claude what to
  change.
- `koko_plan_read_once`: no session row on command or
  edit cards (v1 `sessionLabel` null).
- 750ms answer floor (v1 `answerFloorMs`): computer/
  browser consent ignores answers for 750ms after the
  front card is first seen (`sync_request_custom`
  stamps it; daemon refuses early answers too).

Seeded requests scene unchanged (none of these cards
in the seed), so no parity % claimed; 86.18 vs
fa16153 stands until refs re-capture at 44e1640 and
the composer lane lands. Owed: seeded connector/
notes/plan scenes + ref frames, decline-note field,
agent-name in decline copy (still Claude-hardcoded,
provider not threaded to `request_from_approval`),
read/delete/move/grant card kinds. Not release-ready:
unsigned, no device test.
