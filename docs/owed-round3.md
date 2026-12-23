# Owed round 3 (Properties fold / edit menu / OS protocol / pull-follow)

Recorded from v1 `62b5248` (bundled kokod pin, v0.4.2):
`dock/{frontMatter,FrontMatterProperties,MarkdownPreview,
previewFiles}.ts(x)`, `pulls/{follow,followModel}.ts`,
`transcript/promptLinkOpen.ts`, `dock/Diff.tsx`
(auto-follow call site), `packaging/windows/installer.nsi`
+ `packaging/Info.plist` (v1 registers no `koko://`
handler itself — registration is the owed piece here).
Edit menu is the sibling `feat/edit-menu-062` lane; this
lane does not duplicate it.

## Properties fold (429202e / #1609)

- `src/front_matter.rs`: v1 `frontMatter.ts` ported —
  split/serialize byte-for-byte, scalar/list (block+flow)
  entries editable, nested/block-scalar/anchor entries
  read-only, malformed block renders as source. Edits
  rewrite only the touched entry's lines; quoting/type
  preservation, key validation, `starts_open(count <= 2)`,
  status/type/created summary (32-char truncation).
- Dock file tab: markdown files (`.md/.mdx/.markdown`,
  v1 `previewKind`) open in Preview with a Source toggle
  in the header. Preview paints the Properties panel
  (folded past two properties, header count + summary,
  one press opens the table; drafts/errors/add row keep
  state while folded, keyed by file) over the rendered
  body (transcript block subset). Property edits commit
  on Enter/blur into the file buffer — dirty until Save,
  conflict/convert bars unchanged. Read-only files paint
  the same table as plain text.
- Owed, named: outline rail, task-checkbox toggles,
  preview selection/Select-All claim, Escape-to-clear on
  property fields, other preview kinds
  (table/SVG/HTML/RTF), per-file Preview/Source pref
  persistence. No v1 reference PNG for a markdown file
  tab, so no Δ8 claimed; seeded editor scene unchanged.

## Prompt-link OS protocol registration

- Installer (`scripts/koko.iss`): per-user
  `HKCU\Software\Classes\koko` (`URL:Koko Protocol`,
  `URL Protocol`, DefaultIcon,
  `shell\open\command = "<app>\koko-rune.exe" "%1"`).
  Uninstall deletes the key only while it still points at
  this install, so a handler another app registered later
  survives.
- Shipped single exe self-registers on launch
  (`bundle::register_protocol`, payload builds only — dev
  builds never steal the handler; a moved exe re-points
  on next launch). `--register-protocol` forces + reports
  it for CI. Argv prefill already landed (never sends).
- CI silent install/uninstall now asserts the handler
  after install, its removal after uninstall, and
  single-exe self-registration pointing at itself.
- Owed, named: macOS/Linux registration (no packaged
  build there), single-instance forwarding (a link click
  while running opens a second window reusing the bundled
  daemon, draft prefilled there).

## Pull-follow poller consuming quiet-hours

- `src/pull_follow.rs`: v1 `followModel.ts` +
  `follow.ts` — persisted follows
  (`<app root>/pull-follows.json`, cap 50, malformed
  dropped), signature diff (merged/closed/checks/verdict/
  comments/conflict/ready, draft checks quiet), 60s poll
  doubling to 15min on failures, max 3 in flight,
  unreachable announced once per stretch, GitHub
  rate-limit pause read from the error text, following
  ends on merge/close/unfollow.
- Quiet hours park the reads themselves (local hour via
  Rune `LocalTime` OS time zone): first read after the
  window diffs against the last before it and announces
  once, together. Per-event switches filter; the master
  `notifications` setting gates announcements. Changing
  the quiet window un-parks immediately.
- Live wire: `github.pr.detail {project_id, number,
  repo?}` through the feature lane (fake-daemon tested).
  Auto-follow on `github.pr.create` from a thread
  (auto-follow pref respected, already-followed keeps its
  baseline). Follow/Following toggle on dock PR rows
  (v1 puts it in the PR detail menu; no detail surface
  yet, so the row carries it — seeded rows unchanged).
- Owed, named: OS system notification while unfocused
  (no Rune substrate; in-app notice pill only),
  window-visibility pause (no signal; polls while the
  app runs), machine-federated follows, PR detail
  surface.
