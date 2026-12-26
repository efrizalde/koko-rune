# Behavior lane r42 A — intent-only presses

Base `4f67de0` (origin/main), v1 judge `efrizalde/koko`
`6b5042c` (v0.5.0). Audit source: behaviors-left audit
§2 "Intent-only / no-op presses" — Tailscale opener,
test notification, diff display menu, account switches.
Re-verified at `4f67de0` before wiring:

- Get Tailscale was already real (`rest.open_url_pending`
  -> `tx.open_url_then(TAILSCALE_DOWNLOAD)`, failure
  named in the pane). "What is this?" still recorded an
  intent and painted nothing.
- Send test notification patched a local record only;
  no OS post.
- Diff display sliders had an empty closure.
- Account Default / Projects / Compact idle patched
  local records only; the switch was hard-painted on.

## v1 record (6b5042c) + port

- Machines "What is this?" (`settings/Machines.tsx` ->
  `openIntro(true)`, `machines/NetworkIntro.tsx` intro
  step): explainer with the four unlocks, the Tailscale
  requirement, Get Tailscale when missing
  (`openUrl(TAILSCALE_DOWNLOAD)`), Turn on / Close;
  closing from settings records nothing. Port: in-flow
  explainer card in the Machines pane (house shape)
  with v1 copy/actions; Turn on queues the same
  `MachineAction::SetEnabled(true)` as the card row.
  Deviation, named: the Gargantua hero dialog host
  (artwork + example machine list, first-run
  auto-show/choice file) stays owed — this wires the
  settings press, not the intro surface.
- Send test notification (`settings/Notifications.tsx`
  `test()`): request permission, post
  `{id: settings-test-<now>, title: Koko, body:
  "Notifications are ready. You'll hear when an agent
  needs you."}`; a refused post names "Check
  notification access in system settings and try
  again." Port: `notify::post_test` over the existing
  rune-notify substrate (permission ask rides `post`),
  failure line in the pane. Deviation: button label /
  description do not yet follow live permission state
  (v1 "Enable notifications" vs "Send test
  notification"); the press behavior is v1's either way.
- Diff display menu (`dock/Diff.tsx` sliders Menu +
  `dock/diffSettings.ts`): Layout for this thread
  (Default (Unified/Side by side) / Unified / Side by
  side -> `threads.update{diff_layout}`, null =
  default), Palette (Default / Colorblind-friendly),
  Hide whitespace-only changes, Word-level changes,
  Rich Markdown preview, Files open by default — device
  settings under `diff.settings`, normalized like v1,
  applied + persisted on pick — and Copy patch
  (`threads.diff{include_patch:true}` whole source,
  `patchCopyVerdict` refusals verbatim, clipboard write,
  "Patch copied"). Port: in-flow menu under the source
  strip (base-menu house shape), `DiffSettings` in
  `dock_rpc.rs` with v1's normalize cases as tests,
  layout write with rollback + named failure, copy
  verdict + clipboard in the settle. Deviations, named:
  the settings act on the patch body, which this pane
  does not render yet (file rows open the editor) — they
  persist for it, no visible change is faked; the
  thread record does not carry `diff_layout` into the
  dock yet, so a fresh thread paints Default until
  picked here; the onboarding "Default diff layout"
  pick still records intent instead of writing
  `diff.settings.layout` (onboarding lane).
- Account switches (`settings/Accounts.tsx` detail
  rows): Default for {agent} — there is always one
  default, turning on makes this account it
  (`accounts/actions.ts` makeDefault legacy leg:
  `providers[kind].default_account = instance|null`,
  terminal login = null), turning the default off does
  nothing; Projects Choose… (`ProjectsDialog`:
  checklist of local projects, Save writes
  `providers[kind].project_accounts[path] = instance`,
  unchecked own paths removed, other accounts' paths
  kept, empty copy verbatim); Compact idle threads
  (`AccountIdleCompactionSelect`:
  `providers[kind].idle_compaction[instance]`, Use
  default deletes the key). Port: all three write the
  held settings document and queue the whole-document
  `settings.update`, siblings/unknown keys preserved;
  the switch/select paint from the document. The pane's
  groups are still the seeded terminal logins
  (instance `default`) — the unified multi-account /
  multi-machine surface (shared defaults/profiles,
  Suggest-it row, name/color, remove) stays owed with
  the federation lane; these rows now do the real
  daemon write for the account they paint.

Seeded scenes: explainer/menu/dialog closed, account
switch on with no document, test-notification row
unchanged — parity snaps untouched by construction.

## Gate

Unit tests: v1 diffSettings normalize cases +
patchCopyVerdict reasons (`dock_rpc`), test-announce
copy (`notify`), account provider-doc writes incl.
sibling preservation + no-op default (`settings`),
layout pick/rollback + copy-patch queue/truncated
refusal (`dock`). fmt + clippy `--all-targets
-D warnings` + workspace tests + ohmyrust audit —
results in the lane report. Not release-ready:
unsigned, no device test.
