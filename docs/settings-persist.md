# Settings switch persistence (r26)

Audit vs efrizalde/koko `04b022b` (v0.4.5). Switches that
flipped locally now persist where v1 persists them; nothing
was wired to an invented field.

## Daemon settings document (`settings.update`, whole doc)

Top-level booleans (v1 `settings/primary.tsx`,
`packages/koko-client/src/types.ts` `Settings`):

- `fetch_base_branch` (absent reads on)
- `automatic_worktree_cleanup` (absent reads off)
- `check_harness_versions` (absent reads on)
- `auto_update_daemon` — Updates extra row 9 (v1 paints it
  only for non-local environments; rune paints it always,
  the write is the same field)
- `update_track` — About select now toggles `stable`/`dev`
  and paints the held value (was always "Stable", patch
  always `dev`)

Nested, siblings preserved:

- `ask_deadlines.enabled` — object; absent starts from v1
  `ASK_DEADLINE_DEFAULTS` `{enabled: true, max_seconds: 900}`,
  `max_seconds` kept on toggle. The "Longest wait" select
  row is still not painted in rune.
- `background.save_power_on_battery`,
  `background.keep_awake_while_working` (v1
  `settings/secondary.tsx` spreads `background`). No
  `background` object in the held doc = older daemon;
  nothing is written rather than inventing a partial object.

`apply_doc` loads all of the above with v1's absent-field
defaults, so the switches paint daemon truth on connect.

## Device-local (`device-prefs.json`, live only)

v1 keeps these per-device, never in daemon settings:
app.json keys (`platform/prefs.ts`) and shell-persist keys
(`shell/persist.ts`). Rune stores them in one
`device-prefs.json` beside `notify-prefs.json`, loaded in
shell setup, written through on toggle (temp + rename,
siblings preserved), exact v1 key names:

- `ask_before_close` → `koko.askBeforeClose` (default on)
- `wrap_lines` → `koko.files.wrap` (default on)
- `mask_sensitive` → `privacy.maskSensitive` (default off;
  existing-but-unreadable file keeps masking on, v1
  `privacy/setting.ts`)
- `typeset_math` → `markdown.math` (default on)
- `autosave` → `editor.autosave` (default off, only literal
  `true` is on; the delay slider/`editor.autosaveDelayMs`
  row is still not painted)
- `composer_translucent` → `composer.translucent` (on)
- `badge_count` → `badge.enabled` (on; non-boolean reads on)
- `composer_style` → `composer.shape` (`attached`/`flat`;
  v1 `legacy` paints Flat in rune's two-shape control)

Seeded scenes/tests never load or write the file.

## No v1 field — left honest, not faked

- `share_codex` / `share_opencode`: no such switches or
  settings fields in v1 at 04b022b (sign-in sharing is the
  Accounts lender choice, `shareSignIns`), and rune painted
  no rows for them. Fields and dispatch removed.
- Extra rows 0/2/3 (Offer connectors, Copy missing skills,
  Review before installing): v1 Integrations/Skills/Plugins
  are list panes with no such switches.
- Extra rows 4/5 (Stop dev servers, Clean build output):
  v1 is per-project `thread_cleanup[project_id]`
  (`stop_on_settle` / `clean_on_archive`) in Projects
  settings; a global switch would be a different setting.
- Extra row 6 (Ask before using an app): v1 Computer pane
  has `computer_use.enabled` plus the
  `computer_use.foreground` ask/never select; neither is
  this row's meaning, so it is not mapped onto either.

These rows still flip locally and record their patch only.

## r28: schedules suggestions + Cancel turn

- Extra rows re-checked: row 9 (`auto_update_daemon`)
  already persisted above; rows 0/2/3/4/5/6 still have
  no v1 field and now have a test proving their patches
  never reach the settings document or queue a write.
- Schedules "Not now" hides Suggested for the run only
  (v1 `hideSuggestions`, deliberately not persisted);
  the row X dismisses that template for good (v1
  `dismissSuggestion`), persisted as
  `{"dismissed": [ids]}` in `schedules-suggestions.json`
  beside `device-prefs.json`, loaded live only. A
  template with a like-named schedule is no longer
  suggested (v1 `suggestedTemplates`); v1's
  loaded/failed gate has no rune equivalent because the
  seeded list paints, so suggestions paint with it.
- Requests "Cancel turn" sends `threads.interrupt
  {thread_id}` for the front request's thread (v1
  `cancelTurn`), settling through the same
  `InterruptSettled` arm as silence Stop; the card
  clears when the daemon settles the turn. A front
  request with no thread (seeded rows) sends nothing.
